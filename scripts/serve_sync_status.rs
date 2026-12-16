//! Standard-library Rust memory server for the harness status experiment.

use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const CONTRACT: &str = include_str!("../contracts/sync-assessment.json");

struct Snapshot {
    result: Option<String>,
    error: Option<String>,
    refreshed_at: SystemTime,
    completed: Instant,
    max_age: Duration,
    refreshing: bool,
    sequence: u64,
}

impl Snapshot {
    fn new(max_age: Duration) -> Self {
        Self {
            result: None,
            error: None,
            refreshed_at: UNIX_EPOCH,
            completed: Instant::now(),
            max_age,
            refreshing: true,
            sequence: 0,
        }
    }

    fn response(&self) -> String {
        let ready = self.result.is_some();
        let refreshed_ms = self
            .refreshed_at
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let age = self.completed.elapsed();
        let age_ms = age.as_millis();
        let state = if ready {
            if self.error.is_some() || age >= self.max_age {
                "stale"
            } else {
                "ready"
            }
        } else if self.error.is_some() {
            "error"
        } else {
            "verifying"
        };
        let verified = if ready {
            refreshed_ms.to_string()
        } else {
            "null".to_string()
        };
        let age = if ready {
            age_ms.to_string()
        } else {
            "null".to_string()
        };
        let result = self.result.as_deref().unwrap_or("null");
        let error = self
            .error
            .as_ref()
            .map(|value| format!("\"{}\"", json_escape(value)))
            .unwrap_or_else(|| "null".to_string());
        format!(
            "{{\"service_state\":\"{state}\",\"sequence\":{},\"verified_at_unix_ms\":{},\"age_ms\":{},\"refreshing\":{},\"result\":{},\"error\":{}}}\n",
            self.sequence, verified, age, self.refreshing, result, error
        )
    }
}

fn json_escape(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

struct Assessment {
    script: PathBuf,
    root: PathBuf,
    remote: String,
    branch: String,
    verify_policy: bool,
    timeout: Duration,
}

// GNU timeout kills the assessment process group, including Git helpers.
// Cap the pipe before collecting output, even for an erroneous script.
fn bounded(command: &mut Command, budget: Duration) -> Result<String, String> {
    let run = || -> std::io::Result<String> {
        let (mut reader, writer) = UnixStream::pair()?;
        let mut child = Command::new("timeout")
            .args(["-s", "KILL", &budget.as_secs_f64().to_string()])
            .arg(command.get_program())
            .args(command.get_args())
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .spawn()?;
        let start = Instant::now();
        let mut data = Vec::new();
        let read = (|| -> std::io::Result<()> {
            let mut chunk = [0; 4096];
            loop {
                let left = budget.saturating_sub(start.elapsed());
                if left.is_zero() {
                    return Err(std::io::ErrorKind::TimedOut.into());
                }
                reader.set_read_timeout(Some(left))?;
                let count = reader.read(&mut chunk)?;
                if count == 0 {
                    return Ok(());
                }
                if data.len() + count > 65536 {
                    return Err(std::io::ErrorKind::InvalidData.into());
                }
                data.extend_from_slice(&chunk[..count]);
            }
        })();
        drop(reader);
        let status = child.wait()?;
        read?;
        if !status.success() {
            return Err(std::io::Error::other(format!(
                "sync assessment failed ({status})"
            )));
        }
        String::from_utf8(data).map_err(|_| std::io::ErrorKind::InvalidData.into())
    };
    run().map_err(|e| e.to_string())
}

impl Assessment {
    fn run(&self) -> Result<String, String> {
        let mut command = Command::new("python3");
        command
            .arg(&self.script)
            .arg("--root")
            .arg(&self.root)
            .args(["--remote", &self.remote, "--branch", &self.branch]);
        if self.verify_policy {
            command.arg("--verify-policy");
        }
        let start = Instant::now();
        let output = bounded(&mut command, self.timeout)?;
        self.validate(&output, start)
    }

    fn validate(&self, output: &str, start: Instant) -> Result<String, String> {
        // A custom assessment script can exit successfully with invalid output.
        // Parse exactly one JSON value before inserting it into a socket frame.
        let mut validator = Command::new("jq");
        validator
            .args([
                "-nce",
                "--argjson",
                "contract",
                CONTRACT,
                "--argjson",
                "r",
                output,
                "--arg",
                "root",
            ])
            .arg(&self.root)
            .args([
                "--arg",
                "remote",
                &self.remote,
                "--arg",
                "branch",
                &self.branch,
            ])
            .arg(
                r#"$r | select(.status == "verified win" and .repository_unchanged == true
                and .target == {root:$root,remote:$remote,branch:$branch}
                and (.host_state | type == "string")
                and .host_state != "inconclusive"
                and (.host_state as $s | $contract.states | index($s)))"#,
            );
        let left = self.timeout.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Err("sync assessment timed out".into());
        }
        bounded(&mut validator, left).map(|s| s.trim_end().to_owned())
    }
}

fn refresh(state: &RwLock<Snapshot>, assessment: &Assessment) {
    state.write().unwrap().refreshing = true;
    let result = assessment.run();
    let mut snapshot = state.write().unwrap();
    match result {
        Ok(value) => {
            snapshot.result = Some(value);
            snapshot.error = None;
            snapshot.refreshed_at = SystemTime::now();
            snapshot.completed = Instant::now();
            snapshot.sequence += 1;
        }
        Err(error) => snapshot.error = Some(error),
    }
    snapshot.refreshing = false;
}

struct SocketGuard(PathBuf);
impl Drop for SocketGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut options = std::collections::HashMap::new();
    let mut verify_policy = false;
    let mut args = env::args().skip(1);
    while let Some(name) = args.next() {
        match name.as_str() {
            "--verify-policy" => verify_policy = true,
            "--socket"
            | "--assessment-script"
            | "--root"
            | "--remote"
            | "--branch"
            | "--interval"
            | "--timeout"
            | "--max-requests" => {
                let value = args
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with("--"))
                    .ok_or_else(|| format!("{name} requires a value"))?;
                // Preserve the first supplied value, including the scope of the checkout.
                options.entry(name).or_insert(value);
            }
            _ => return Err(format!("unknown option: {name}").into()),
        }
    }
    let root = options
        .remove("--root")
        .ok_or("--root requires an exact checkout root")?;
    let mut option =
        |name: &str, default: &str| options.remove(name).unwrap_or_else(|| default.to_owned());
    let socket = PathBuf::from(option("--socket", "/tmp/harness-sync-status-rust.sock"));
    let interval = option("--interval", "5").parse::<f64>()?;
    let timeout = option("--timeout", "120").parse::<u64>()?;
    let max_requests = option("--max-requests", "0").parse::<u64>()?;
    if !(0.1..=86400.).contains(&interval) || !(1..=3600).contains(&timeout) {
        return Err("use interval 0.1..86400s and timeout 1..3600s".into());
    }
    let interval = Duration::from_secs_f64(interval);
    let timeout = Duration::from_secs(timeout);
    let assessment = Assessment {
        timeout,
        script: fs::canonicalize(option(
            "--assessment-script",
            "scripts/run_sync_assessment.py",
        ))?,
        root: fs::canonicalize(root)?,
        remote: option("--remote", "origin"),
        branch: option("--branch", "main"),
        verify_policy,
    };
    if socket.exists() {
        return Err(format!("socket already exists: {}", socket.display()).into());
    }
    let state = Arc::new(RwLock::new(Snapshot::new(interval + timeout)));
    refresh(&state, &assessment);
    let listener = UnixListener::bind(&socket)?;
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600))?;
    let _guard = SocketGuard(socket);
    let stopping = Arc::new(AtomicBool::new(false));
    let refresh_state = Arc::clone(&state);
    let refresh_stop = Arc::clone(&stopping);
    let worker = thread::spawn(move || {
        while !refresh_stop.load(Ordering::Relaxed) {
            thread::park_timeout(interval);
            if !refresh_stop.load(Ordering::Relaxed) {
                refresh(&refresh_state, &assessment);
            }
        }
    });
    let mut served = 0;
    for connection in listener.incoming() {
        let stream = connection?;
        let _ = serve_client(stream, &state, &mut served, max_requests);
        if max_requests > 0 && served >= max_requests {
            break;
        }
    }
    stopping.store(true, Ordering::Relaxed);
    worker.thread().unpark();
    worker.join().unwrap();
    Ok(())
}

fn serve_client(
    stream: UnixStream,
    state: &RwLock<Snapshot>,
    served: &mut u64,
    limit: u64,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream);
    let start = Instant::now();
    for _ in 0..256 {
        let response = state.read().unwrap().response();
        reader
            .get_ref()
            .set_write_timeout(Some(Duration::from_secs(1)))?;
        reader.get_mut().write_all(response.as_bytes())?;
        *served += 1;
        if limit > 0 && *served >= limit {
            break;
        }
        let deadline =
            (Instant::now() + Duration::from_secs(1)).min(start + Duration::from_secs(10));
        let mut remaining = 4096;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(());
            }
            reader.get_ref().set_read_timeout(Some(left))?;
            let bytes = reader.fill_buf()?;
            if bytes.is_empty() {
                return Ok(());
            }
            let newline = bytes.iter().position(|&b| b == b'\n');
            let n = newline.map_or(bytes.len(), |i| i + 1);
            if n > remaining {
                return Ok(());
            }
            reader.consume(n);
            if newline.is_some() {
                break;
            }
            remaining -= n;
            if remaining == 0 {
                return Ok(());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_json_errors() {
        assert_eq!(json_escape("a\n\"b\\"), "a\\n\\\"b\\\\");
    }

    #[test]
    fn response_exposes_freshness_and_result() {
        let snapshot = Snapshot {
            result: Some("{\"status\":\"verified win\"}\n".trim_end().to_string()),
            error: None,
            refreshed_at: SystemTime::now(),
            refreshing: false,
            sequence: 2,
            ..Snapshot::new(Duration::from_secs(125))
        };
        let response = snapshot.response();
        assert!(response.contains("\"service_state\":\"ready\""));
        assert!(response.contains("\"sequence\":2"));
        assert!(response.contains("\"result\":{\"status\":\"verified win\"}"));
        assert_eq!(response.lines().count(), 1);
    }

    #[test]
    fn failed_and_expired_snapshots_keep_history() {
        let mut state = Snapshot::new(Duration::from_secs(60));
        state.refreshing = false;
        state.error = Some("offline".into());
        assert!(state.response().contains(r#""service_state":"error""#));
        assert!(state.response().contains(r#""age_ms":null"#));
        state.result = Some("{}".into());
        state.sequence = 1;
        state.refreshed_at = UNIX_EPOCH + Duration::from_secs(42);
        let stale = state.response();
        assert!(stale.contains(r#""service_state":"stale""#));
        assert!(stale.contains(r#""verified_at_unix_ms":42000"#));
        assert!(stale.contains(r#""sequence":1"#));
        state.error = None;
        state.max_age = Duration::ZERO;
        assert!(state.response().contains(r#""service_state":"stale""#));
    }

    #[test]
    fn validates_one_conclusive_result_for_the_exact_target() {
        let assessment = Assessment {
            script: PathBuf::new(),
            root: "/checkout".into(),
            remote: "origin".into(),
            branch: "main".into(),
            verify_policy: false,
            timeout: Duration::from_secs(2),
        };
        let good = r#"{"status":"verified win","repository_unchanged":true,"target":{"root":"/checkout","remote":"origin","branch":"main"},"host_state":"dirty"}"#;
        assert_eq!(assessment.validate(good, Instant::now()).unwrap(), good);
        for bad in [
            "invalid".into(),
            format!("{good}{good}"),
            good.replace("dirty", "inconclusive"),
            good.replace("dirty", "unknown"),
            good.replace(r#""dirty""#, "null"),
            good.replace("main", "other"),
            good.replace("true", "false"),
        ] {
            assert!(assessment.validate(&bad, Instant::now()).is_err());
        }
    }

    #[test]
    fn child_deadline_and_output_cap() {
        let start = Instant::now();
        assert!(bounded(Command::new("sleep").arg("5"), Duration::from_millis(100)).is_err());
        assert!(start.elapsed() < Duration::from_secs(3));
        assert!(bounded(
            Command::new("head").args(["-c", "65537", "/dev/zero"]),
            Duration::from_secs(2)
        )
        .is_err());
    }

    #[test]
    fn idle_and_oversize_clients_yield_to_next_reader() {
        let state = RwLock::new(Snapshot::new(Duration::from_secs(60)));
        let mut served = 0;
        for request in [vec![], vec![b'a'; 4097], b"next\n".to_vec()] {
            let (mut client, server) = UnixStream::pair().unwrap();
            client.write_all(&request).unwrap();
            let start = Instant::now();
            let _ = serve_client(server, &state, &mut served, 4);
            assert!(start.elapsed() < Duration::from_secs(3));
            let mut replies = String::new();
            client.read_to_string(&mut replies).unwrap();
            assert_eq!(
                replies.lines().count(),
                if request.ends_with(b"\n") { 2 } else { 1 }
            );
        }
        assert_eq!(served, 4);
    }
}
