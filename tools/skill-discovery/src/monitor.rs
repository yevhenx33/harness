//! A bounded, one-shot poller. Scheduling and activation are external.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs::OpenOptions,
    os::unix::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawFd,
    },
    path::PathBuf,
};

const VERSION: u64 = 2;
const MAX_PENDING: usize = 128;
const MAX_PER_RUN: usize = 2;

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
    fn geteuid() -> u32;
}

struct Lock(fs::File);
impl Lock {
    fn acquire(dir: &Path) -> Result<Self> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .mode(0o600)
            .open(dir.join("monitor.lock"))?;
        // The descriptor releases the kernel lock even if the process crashes.
        if unsafe { flock(file.as_raw_fd(), 2 | 4) } != 0 {
            return Err("monitor already running or lock unavailable".into());
        }
        Ok(Self(file))
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = unsafe { flock(self.0.as_raw_fd(), 8) };
    }
}

struct Config {
    repo: String,
    branch: String,
    actor: String,
    state_dir: PathBuf,
    cwd: PathBuf,
    installed: PathBuf,
    baseline: String,
    discovery: Discovery,
    context: String,
}

fn sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn component(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.contains("..")
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}
fn bounded_json(path: &Path) -> Result<Value> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.file_type().is_file()
        || meta.len() > 64 * 1024
        || meta.uid() != unsafe { geteuid() }
        || meta.mode() & 0o022 != 0
    {
        return Err("invalid or oversized monitor file".into());
    }
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing configuration field: {key}").into())
}
impl Config {
    fn load(path: &Path) -> Result<Self> {
        let v = bounded_json(path)?;
        let version = v.get("version").and_then(Value::as_u64);
        if !matches!(version, Some(2 | 3))
            || (version == Some(2) && v.get("additional_roots").is_some())
        {
            return Err("unsupported monitor configuration".into());
        }
        let repo = field(&v, "repo")?.to_owned();
        let parts: Vec<_> = repo.split('/').collect();
        let actor = field(&v, "actor")?.to_owned();
        let baseline = field(&v, "baseline")?.to_owned();
        let target = field(&v, "target")?;
        let branch = field(&v, "branch")?.to_owned();
        let profile = field(&v, "profile")?.to_owned();
        let scope = field(&v, "scope")?.to_owned();
        if parts.len() != 2
            || !parts.iter().all(|s| component(s))
            || !component(&actor)
            || !sha(&baseline)
            || !component(target)
            || !valid_branch(&branch)
            || !skill_profiles::valid_name(&profile)
            || !valid_scope(&scope)
        {
            return Err("invalid monitor target selector".into());
        }
        let path = |key| -> Result<PathBuf> {
            let p = PathBuf::from(field(&v, key)?);
            if !p.is_absolute() {
                return Err(format!("{key} must be absolute").into());
            }
            let p = fs::canonicalize(p)?;
            if !p.is_dir() || p.to_str().is_none() {
                return Err(format!("{key} must be a UTF-8 directory").into());
            }
            Ok(p)
        };
        let state_dir = path("state_dir")?;
        let meta = fs::metadata(&state_dir)?;
        let uid = unsafe { geteuid() };
        if meta.uid() != uid || meta.mode() & 0o077 != 0 {
            return Err("state directory must be private and user-owned".into());
        }
        let cwd = path("cwd")?;
        let installed = path("installed")?;
        let home = path("codex_home")?;
        let machine_id = fs::read_to_string("/etc/machine-id")?;
        let machine_id = machine_id.trim();
        if machine_id.len() != 32
            || !machine_id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || machine_id.bytes().all(|b| b == b'0')
        {
            return Err("monitor requires a valid machine identity".into());
        }
        let mut extra = BTreeMap::new();
        if version == Some(3) {
            let rows = v
                .get("additional_roots")
                .and_then(Value::as_array)
                .ok_or("missing additional_roots")?;
            if rows.len() > 1 {
                return Err("too many installation roots".into());
            }
            for row in rows {
                let p = PathBuf::from(field(row, "installed")?);
                let scope = field(row, "scope")?;
                if !p.is_absolute() || !valid_scope(scope) {
                    return Err("invalid installation root or scope".into());
                }
                let p = fs::canonicalize(p)?;
                if !p.is_dir()
                    || p.to_str().is_none()
                    || p == installed
                    || extra.insert(p, scope.to_string()).is_some()
                {
                    return Err("invalid or duplicate installation root".into());
                }
            }
        }
        let mut identity = json!({
            "version": VERSION, "host": "github.com", "machine": machine_id,
            "uid": uid, "target": target, "repo": repo, "branch": branch, "actor": actor,
            "cwd": cwd, "installed": installed, "codex_home": home, "profile": profile,
            "scope": scope, "baseline": baseline,
        });
        if !extra.is_empty() {
            identity["additional_roots"] = json!(extra);
        }
        let digest = Sha256::digest(serde_json::to_vec(&identity)?);
        Ok(Self {
            repo,
            branch,
            actor,
            baseline,
            state_dir,
            cwd,
            installed,
            discovery: Discovery {
                extra,
                profile,
                scope,
                home: Some(home),
            },
            context: format!("harness/local-skill-discovery/{digest:x}"),
        })
    }
}

#[derive(Debug)]
struct State {
    held: BTreeMap<String, (String, String)>,
    last: String,
    pending: Vec<String>,
    retries: BTreeMap<String, (u64, u64, String)>,
}
fn load_state(c: &Config) -> Result<State> {
    let path = c.state_dir.join("state.json");
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(State {
                last: c.baseline.clone(),
                pending: vec![],
                held: BTreeMap::new(),
                retries: BTreeMap::new(),
            });
        }
        Err(e) => return Err(e.into()),
        Ok(_) => (),
    }
    let v = bounded_json(&path)?;
    if v.get("version").and_then(Value::as_u64) != Some(VERSION) {
        return Err("unsupported state version".into());
    }
    if field(&v, "context")? != c.context {
        return Err("monitor state belongs to a different target".into());
    }
    let last = field(&v, "last")?.to_owned();
    let values = v
        .get("pending")
        .and_then(Value::as_array)
        .ok_or("invalid pending queue")?;
    let pending: Vec<String> = values
        .iter()
        .map(|v| v.as_str().unwrap_or("").to_owned())
        .collect();
    if !sha(&last)
        || pending.len() > MAX_PENDING
        || pending.iter().any(|s| !sha(s))
        || pending.iter().collect::<BTreeSet<_>>().len() != pending.len()
    {
        return Err("invalid monitor state".into());
    }
    let retries: BTreeMap<String, (u64, u64, String)> = match v.get("retries") {
        Some(value) => serde_json::from_value(value.clone())?,
        None => BTreeMap::new(),
    };
    for (id, (delay, _, key)) in &retries {
        if !pending.contains(id) || !(300..=21600).contains(delay) || !sha(key) {
            return Err("invalid retry state".into());
        }
    }
    let held: BTreeMap<String, (String, String)> = match v.get("held") {
        Some(value) => serde_json::from_value(value.clone())?,
        None => BTreeMap::new(),
    };
    for (id, (name, key)) in &held {
        if !pending.contains(id)
            || retries.contains_key(id)
            || !skill_profiles::valid_name(name)
            || key.len() != 64
            || !key.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err("invalid inventory hold".into());
        }
    }
    Ok(State {
        held,
        last,
        pending,
        retries,
    })
}
fn save_state(c: &Config, state: &State) -> Result<()> {
    let dir = &c.state_dir;
    let tmp = dir.join("state.json.tmp");
    match fs::symlink_metadata(&tmp) {
        Ok(meta) if meta.file_type().is_file() && meta.uid() == unsafe { geteuid() } => {
            fs::remove_file(&tmp)?
        }
        Ok(_) => return Err("invalid stale state file".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    serde_json::to_writer(
        &mut f,
        &json!({"version":VERSION,"context":c.context,"last":state.last,"pending":state.pending,"retries":state.retries,"held":state.held}),
    )?;
    f.write_all(b"\n")?;
    f.sync_all()?;
    fs::rename(&tmp, dir.join("state.json"))?;
    fs::File::open(dir)?.sync_all()?;
    Ok(())
}

fn gh(root: &Path, binary: &Path, args: &[&str]) -> Result<Value> {
    Ok(serde_json::from_slice(&run_limit(
        root,
        binary,
        args,
        1024 * 1024,
    )?)?)
}
trait StatusApi {
    fn head(&self, c: &Config) -> Result<String>;
    fn next(&self, c: &Config, last: &str, head: &str) -> Result<Vec<String>>;
    fn check(&self, c: &Config, commit: &str, head: &str, codex: &Path) -> Result<Vec<String>>;
    fn verify_actor(&self, c: &Config) -> Result<()>;
    fn current(&self, c: &Config, commit: &str) -> Result<Option<(String, String)>>;
    fn post(&self, c: &Config, commit: &str, state: &str, description: &str) -> Result<()>;
}
struct GitHub<'a>(&'a Path);
impl StatusApi for GitHub<'_> {
    fn head(&self, c: &Config) -> Result<String> {
        remote::Client::new(self.0, &c.repo, &c.state_dir).head(&c.branch)
    }
    fn next(&self, c: &Config, last: &str, head: &str) -> Result<Vec<String>> {
        remote::Client::new(self.0, &c.repo, &c.state_dir).next(last, head)
    }
    fn check(&self, c: &Config, commit: &str, head: &str, codex: &Path) -> Result<Vec<String>> {
        remote::Client::new(self.0, &c.repo, &c.state_dir).check(
            commit,
            head,
            &c.cwd,
            &c.installed,
            codex,
            &c.discovery,
        )
    }
    fn verify_actor(&self, c: &Config) -> Result<()> {
        let actor = gh(&c.state_dir, self.0, &["api", "user"])?;
        if actor.get("login").and_then(Value::as_str) != Some(&c.actor) {
            return Err("GitHub authenticated actor mismatch".into());
        }
        Ok(())
    }
    fn current(&self, c: &Config, commit: &str) -> Result<Option<(String, String)>> {
        current_status(c, self.0, commit)
    }
    fn post(&self, c: &Config, commit: &str, state: &str, description: &str) -> Result<()> {
        let endpoint = format!("repos/{}/statuses/{commit}", c.repo);
        let state_arg = format!("state={state}");
        let context_arg = format!("context={}", c.context);
        let description_arg = format!("description={description}");
        gh(
            &c.state_dir,
            self.0,
            &[
                "api",
                "--method",
                "POST",
                &endpoint,
                "-f",
                &state_arg,
                "-f",
                &context_arg,
                "-f",
                &description_arg,
            ],
        )?;
        Ok(())
    }
}
fn current_status(c: &Config, gh_bin: &Path, commit: &str) -> Result<Option<(String, String)>> {
    let status_url = format!("https://api.github.com/repos/{}/statuses/{commit}", c.repo);
    for page in 1..=5 {
        let endpoint = format!(
            "repos/{}/commits/{commit}/statuses?per_page=100&page={page}",
            c.repo
        );
        let v = gh(&c.state_dir, gh_bin, &["api", &endpoint])?;
        let statuses = v.as_array().ok_or("GitHub status list missing")?;
        for s in statuses {
            if s.get("context").and_then(Value::as_str) == Some(c.context.as_str()) {
                if s.pointer("/creator/login").and_then(Value::as_str) != Some(&c.actor)
                    || !s
                        .get("url")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .eq_ignore_ascii_case(&status_url)
                {
                    return Err("conflicting status context or author".into());
                }
                return Ok(Some((
                    field(s, "state")?.to_owned(),
                    field(s, "description")?.to_owned(),
                )));
            }
        }
        if statuses.len() < 100 {
            return Ok(None);
        }
    }
    Err("GitHub status pagination limit exceeded".into())
}
fn publish(
    c: &Config,
    api: &impl StatusApi,
    commit: &str,
    state: &str,
    description: &str,
) -> Result<()> {
    let expected = (state.to_owned(), description.to_owned());
    if api.current(c, commit)?.as_ref() == Some(&expected) {
        return Ok(());
    }
    api.post(c, commit, state, description)?;
    if api.current(c, commit)?.as_ref() != Some(&expected) {
        return Err("GitHub status not independently confirmed".into());
    }
    Ok(())
}
enum Retry {
    None,
    Transient,
    Inventory(String, String),
}
// Both the pending queue and first-parent replay must resolve publication before
// mutating the checkpoint. A superseded release has no applicable public result.
fn resolve(
    c: &Config,
    api: &impl StatusApi,
    codex: &Path,
    commit: &str,
    head: &str,
) -> Result<Retry> {
    let (ok, retry, description) = match api.check(c, commit, head, codex) {
        Ok(names) if names.is_empty() => (true, Retry::None, "No profiled skill changed"),
        Ok(names) => {
            eprintln!("{commit}: verified {}", names.join(", "));
            (true, Retry::None, "Local skill discovery verified")
        }
        Err(e) => {
            if let Some(reason) = e.downcast_ref::<remote::Superseded>() {
                // Keep the existing context ownership and pagination checks even without a POST.
                api.current(c, commit)?;
                writeln!(std::io::stderr().lock(),
                    "historical/unverified commit={commit} tip={head} context={} reason={reason} status=unchanged", c.context)?;
                return Ok(Retry::None);
            }
            eprintln!("{commit}: local discovery unverified: {e}");
            if e.is::<Unprofiled>() {
                (
                    false,
                    Retry::None,
                    "New skill missing from activation profile",
                )
            } else {
                let retry = e
                    .downcast_ref::<InventoryFailure>()
                    .and_then(|failure| {
                        inventory_key(c, head, &failure.name)
                            .ok()
                            .map(|key| Retry::Inventory(failure.name.clone(), key))
                    })
                    .unwrap_or(Retry::Transient);
                (false, retry, "Local discovery unverified; see host journal")
            }
        }
    };
    publish(
        c,
        api,
        commit,
        if ok { "success" } else { "failure" },
        description,
    )?;
    Ok(retry)
}

pub fn configured_check(path: &Path, commit: &str, codex: &Path, gh: &Path) -> Result<Vec<String>> {
    let c = Config::load(path)?;
    let api = remote::Client::new(gh, &c.repo, &c.state_dir);
    let head = api.head(&c.branch)?;
    api.next(commit, &head)?;
    api.check(commit, &head, &c.cwd, &c.installed, codex, &c.discovery)
}

pub fn tick(config_path: &Path, codex: &Path, gh_bin: &Path) -> Result<()> {
    let c = Config::load(config_path)?;
    let _lock = Lock::acquire(&c.state_dir)?;
    poll(&c, codex, &GitHub(gh_bin))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        os::unix::fs::PermissionsExt,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture {
        root: PathBuf,
        source: PathBuf,
        cache: PathBuf,
        c: Config,
        codex: PathBuf,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    fn command(root: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }
    fn target_config(root: &Path, baseline: &str) -> Value {
        for dir in ["state", "installed", "codex"] {
            fs::create_dir(root.join(dir)).unwrap();
        }
        fs::set_permissions(root.join("state"), fs::Permissions::from_mode(0o700)).unwrap();
        json!({
            "version": VERSION, "target": "fixture", "repo": "owner/repo", "actor": "fixture",
            "branch": "main", "profile": "core", "scope": "user", "baseline": baseline,
            "state_dir": root.join("state"), "cwd": root, "installed": root.join("installed"),
            "codex_home": root.join("codex"),
        })
    }
    fn load_config(path: &Path, config: &Value) -> Config {
        fs::write(path, config.to_string()).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        Config::load(path).unwrap()
    }
    fn fake_codex(c: &Config, path: &Path) {
        let listing = json!({"id":2,"result":{"data":[{"cwd":c.cwd,"errors":[],"skills":[{"name":"new","path":c.installed.join("new/SKILL.md"),"enabled":true,"scope":c.discovery.scope}]}]}}).to_string();
        fs::write(path, format!(
            "#!/bin/sh\n[ \"$PWD\" = '{}' ] && [ \"$CODEX_HOME\" = '{}' ] || exit 9\nread x\nprintf '%s\\n' '{{\"id\":1,\"result\":{{}}}}'\nread x\nread x\nprintf '%s\\n' '{}'\n",
            c.cwd.display(), c.discovery.home.as_ref().unwrap().display(), listing,
        )).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fn fixture() -> Fixture {
        let root = env::temp_dir().join(format!(
            "harness-monitor-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir(&root).unwrap();
        let source = root.join("source");
        fs::create_dir(&source).unwrap();
        command(&source, &["init", "-q"]);
        command(&source, &["config", "user.name", "Fixture"]);
        command(
            &source,
            &["config", "user.email", "fixture@example.invalid"],
        );
        fs::create_dir_all(source.join("contracts")).unwrap();
        fs::write(source.join("contracts/skill-activation.txt"), "old\n").unwrap();
        command(&source, &["add", "."]);
        command(&source, &["commit", "-qm", "base"]);
        let baseline = command(&source, &["rev-parse", "HEAD"]);
        let remote = root.join("remote.git");
        command(&root, &["init", "--bare", "-q", remote.to_str().unwrap()]);
        command(
            &source,
            &["remote", "add", "origin", remote.to_str().unwrap()],
        );
        command(&source, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        let cache = root.join("cache.git");
        command(
            &root,
            &[
                "clone",
                "--bare",
                "-q",
                remote.to_str().unwrap(),
                cache.to_str().unwrap(),
            ],
        );
        let codex = root.join("fake-codex");
        let c = load_config(&root.join("config.json"), &target_config(&root, &baseline));
        fake_codex(&c, &codex);
        Fixture {
            root,
            source,
            cache,
            c,
            codex,
        }
    }
    fn add_skill(f: &Fixture) -> String {
        fs::write(
            f.source.join("contracts/skill-activation.txt"),
            "old\nnew\n",
        )
        .unwrap();
        fs::create_dir_all(f.source.join("skills/new")).unwrap();
        fs::write(
            f.source.join("skills/new/SKILL.md"),
            "---\nname: new\ndescription: test\n---\n",
        )
        .unwrap();
        command(&f.source, &["add", "."]);
        command(&f.source, &["commit", "-qm", "new skill"]);
        command(&f.source, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        command(&f.source, &["rev-parse", "HEAD"])
    }
    fn install(f: &Fixture) {
        fs::create_dir_all(f.c.installed.join("new")).unwrap();
        fs::copy(
            f.source.join("skills/new/SKILL.md"),
            f.c.installed.join("new/SKILL.md"),
        )
        .unwrap();
    }
    struct FakeApi {
        superseded: RefCell<Option<String>>,
        conflict: Cell<bool>,
        cache: PathBuf,
        statuses: RefCell<BTreeMap<(String, String), (String, String)>>,
        head_reads: Cell<usize>,
        posts: Cell<usize>,
        ambiguous: Cell<bool>,
        bad_actor: Cell<bool>,
    }
    impl FakeApi {
        fn new(f: &Fixture) -> Self {
            Self {
                cache: f.cache.clone(),
                superseded: RefCell::new(None),
                conflict: Cell::new(false),
                statuses: RefCell::new(BTreeMap::new()),
                head_reads: Cell::new(0),
                posts: Cell::new(0),
                ambiguous: Cell::new(false),
                bad_actor: Cell::new(false),
            }
        }
    }
    impl StatusApi for FakeApi {
        fn head(&self, c: &Config) -> Result<String> {
            self.head_reads.set(self.head_reads.get() + 1);
            let tracking = format!("refs/remotes/origin/{}", c.branch);
            let refspec = format!("refs/heads/{}:{tracking}", c.branch);
            git(&self.cache, &["fetch", "--no-tags", "origin", &refspec])?;
            Ok(
                String::from_utf8(git(&self.cache, &["rev-parse", &tracking])?)?
                    .trim()
                    .to_owned(),
            )
        }
        fn next(&self, _: &Config, last: &str, head: &str) -> Result<Vec<String>> {
            git(&self.cache, &["merge-base", "--is-ancestor", last, head])?;
            let range = format!("{last}..{head}");
            let list = String::from_utf8(git(
                &self.cache,
                &["rev-list", "--first-parent", "--reverse", &range],
            )?)?;
            let commits: Vec<String> = list.lines().take(2).map(str::to_owned).collect();
            if let Some(first) = commits.first() {
                if String::from_utf8(git(&self.cache, &["rev-parse", &format!("{first}^1")])?)?
                    .trim()
                    != last
                {
                    return Err("history gap".into());
                }
            }
            Ok(commits)
        }
        fn check(&self, c: &Config, commit: &str, head: &str, codex: &Path) -> Result<Vec<String>> {
            if commit != head && self.superseded.borrow().as_deref() == Some(commit) {
                return Err(remote::Superseded("new package replaced".into()).into());
            }
            check(
                &self.cache,
                commit,
                &c.cwd,
                &c.installed,
                codex,
                TIMEOUT,
                &format!("refs/remotes/origin/{}", c.branch),
                &c.discovery,
            )
        }
        fn verify_actor(&self, _: &Config) -> Result<()> {
            if self.bad_actor.get() {
                Err("actor unavailable".into())
            } else {
                Ok(())
            }
        }
        fn current(&self, c: &Config, sha: &str) -> Result<Option<(String, String)>> {
            if self.conflict.get() {
                return Err("conflicting status author".into());
            }
            Ok(self
                .statuses
                .borrow()
                .get(&(c.context.clone(), sha.to_owned()))
                .cloned())
        }
        fn post(&self, c: &Config, sha: &str, state: &str, description: &str) -> Result<()> {
            self.posts.set(self.posts.get() + 1);
            self.statuses.borrow_mut().insert(
                (c.context.clone(), sha.to_owned()),
                (state.to_owned(), description.to_owned()),
            );
            if self.ambiguous.replace(false) {
                return Err("ambiguous mutation".into());
            }
            Ok(())
        }
    }

    #[test]
    fn independent_targets_at_same_commit_isolate_status_and_checkpoint() {
        let f = fixture();
        let api = FakeApi::new(&f);
        let commit = add_skill(&f);
        command(
            &f.source,
            &["push", "-q", "origin", "HEAD:refs/heads/release/other"],
        );
        install(&f);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.current(&f.c, &commit).unwrap().unwrap().0, "success");
        let checkpoint = fs::read(f.c.state_dir.join("state.json")).unwrap();

        let second = f.root.join("second");
        fs::create_dir(&second).unwrap();
        let path = second.join("config.json");
        let mut config = target_config(&second, &f.c.baseline);
        config["branch"] = json!("release/other");
        config["scope"] = json!("repo");
        let mut c = load_config(&path, &config);
        let isolated_dir = c.state_dir.clone();
        assert_ne!(c.context, f.c.context);
        assert_eq!(c.context, Config::load(&path).unwrap().context);
        assert!(api.current(&c, &commit).unwrap().is_none());
        c.state_dir = f.c.state_dir.clone();
        let codex = second.join("fake-codex");
        fake_codex(&c, &codex);
        assert!(poll(&c, &codex, &api)
            .unwrap_err()
            .to_string()
            .contains("different target"));
        assert_eq!(api.head_reads.get(), 1);
        assert_eq!(
            fs::read(c.state_dir.join("state.json")).unwrap(),
            checkpoint
        );

        c.state_dir = isolated_dir;
        let legacy = json!({"version":1,"last":commit,"pending":[]}).to_string();
        fs::write(c.state_dir.join("state.json"), &legacy).unwrap();
        fs::set_permissions(
            c.state_dir.join("state.json"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        assert!(poll(&c, &codex, &api)
            .unwrap_err()
            .to_string()
            .contains("unsupported state version"));
        assert_eq!(api.head_reads.get(), 1);
        assert_eq!(
            fs::read_to_string(c.state_dir.join("state.json")).unwrap(),
            legacy
        );
        fs::remove_file(c.state_dir.join("state.json")).unwrap();

        poll(&c, &codex, &api).unwrap();
        assert_eq!(api.current(&c, &commit).unwrap().unwrap().0, "failure");
        assert_eq!(api.current(&f.c, &commit).unwrap().unwrap().0, "success");
        assert_eq!(load_state(&c).unwrap().pending, vec![commit.clone()]);
        fs::create_dir(c.installed.join("new")).unwrap();
        fs::copy(
            f.c.installed.join("new/SKILL.md"),
            c.installed.join("new/SKILL.md"),
        )
        .unwrap();
        poll(&c, &codex, &api).unwrap();
        assert_eq!(api.current(&c, &commit).unwrap().unwrap().0, "success");
        assert!(load_state(&c).unwrap().pending.is_empty());
        assert_eq!(api.posts.get(), 3);
    }

    #[test]
    fn hold_survives_restart_until_nested_correction() {
        let f = fixture();
        let api = FakeApi::new(&f);
        let id = add_skill(&f);
        install(&f);
        let path = f.c.installed.join("new/SKILL.md");
        let original = fs::read(&path).unwrap();
        fs::write(&path, vec![b'x'; original.len()]).unwrap();
        poll(&f.c, &f.codex, &api).unwrap();
        let state = load_state(&f.c).unwrap();
        assert!(state.held.contains_key(&id));
        assert_eq!(state.due(&f.c, u64::MAX, &id), None);
        api.bad_actor.set(true);
        fs::create_dir(f.c.installed.join("unrelated")).unwrap();
        poll(&f.c, &f.codex, &api).unwrap();
        let extra = f.c.installed.join("new/addition");
        fs::write(&extra, "added").unwrap();
        assert_eq!(state.due(&f.c, 0, &id), Some(0));
        api.bad_actor.set(false);
        poll(&f.c, &f.codex, &api).unwrap();
        let state = load_state(&f.c).unwrap();
        fs::remove_file(extra).unwrap();
        assert_eq!(state.due(&f.c, 0, &id), Some(0));
        poll(&f.c, &f.codex, &api).unwrap();
        fs::write(path, original).unwrap();
        poll(&f.c, &f.codex, &api).unwrap();
        assert!(load_state(&f.c).unwrap().pending.is_empty());
        assert_eq!(api.current(&f.c, &id).unwrap().unwrap().0, "success");
    }
    #[test]
    fn transient_backoff_and_legacy_pending() {
        let f = fixture();
        let id = "b".repeat(40);
        let path = f.c.state_dir.join("state.json");
        fs::write(
            &path,
            json!({"version":2,"last":id,"context":f.c.context,"pending":[id]}).to_string(),
        )
        .unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
        let mut state = load_state(&f.c).unwrap();
        assert_eq!(state.due(&f.c, 1, &id), Some(0));
        for (now, delay) in [(1, 300), (301, 600), (901, 1200)] {
            state.pending.clear();
            state.record(&id, Retry::Transient, now, &id);
            save_state(&f.c, &state).unwrap();
            state = load_state(&f.c).unwrap();
            assert_eq!(state.due(&f.c, now + delay - 1, &id), None);
            assert_eq!(state.due(&f.c, now + delay, &id), Some(0));
            assert_eq!(state.due(&f.c, now, &"c".repeat(40)), Some(0));
        }
    }
    #[test]
    fn trusted_roots_are_unique_and_scope_bound() {
        let f = fixture();
        let path = f.root.join("config.json");
        let mut v = bounded_json(&path).unwrap();
        v["version"] = json!(3);
        v["additional_roots"] = json!([]);
        assert_eq!(load_config(&path, &v).context, f.c.context);
        save_state(&f.c, &load_state(&f.c).unwrap()).unwrap();
        let second = f.root.join("second");
        fs::create_dir_all(second.join("new")).unwrap();
        fs::write(second.join("new/SKILL.md"), "new").unwrap();
        v["additional_roots"] = json!([{"installed":second,"scope":"repo"}]);
        let c = load_config(&path, &v);
        assert_ne!(c.context, f.c.context);
        assert!(load_state(&c).is_err());
        let delta = Changes {
            active: vec!["new".into()],
            removed: vec![],
        };
        let bindings = bind(&c.installed, &c.discovery, &delta).unwrap();
        let mut row = json!({"data":[{"cwd":c.cwd,"errors":[],"skills":[{"name":"new","path":second.join("new/SKILL.md"),"scope":"user","enabled":true}]}]});
        assert!(validate_listing(&row, &c.cwd, &bindings, &[]).is_err());
        row["data"][0]["skills"][0]["scope"] = json!("repo");
        validate_listing(&row, &c.cwd, &bindings, &[]).unwrap();
        fs::create_dir(c.installed.join("new")).unwrap();
        assert!(bind(&c.installed, &c.discovery, &delta).is_err());
        v["additional_roots"][0]["installed"] = json!(c.installed);
        fs::write(&path, v.to_string()).unwrap();
        assert!(Config::load(&path).is_err());
    }
    #[test]
    fn missing_install_reports_failure_then_recovers_without_duplicate_posts() {
        let f = fixture();
        let api = FakeApi::new(&f);
        let new = add_skill(&f);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.current(&f.c, &new).unwrap().unwrap().0, "failure");
        let s = load_state(&f.c).unwrap();
        assert_eq!(s.last, new);
        assert_eq!(s.pending, vec![new.clone()]);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.posts.get(), 1);
        install(&f);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.current(&f.c, &new).unwrap().unwrap().0, "success");
        assert!(load_state(&f.c).unwrap().pending.is_empty());
        assert_eq!(api.posts.get(), 2);
    }
    #[test]
    fn new_unprofiled_skill_fails_without_endless_retry_then_profile_fix_passes() {
        let f = fixture();
        let api = FakeApi::new(&f);
        fs::create_dir_all(f.source.join("skills/new")).unwrap();
        fs::write(
            f.source.join("skills/new/SKILL.md"),
            "---\nname: new\ndescription: test\n---\n",
        )
        .unwrap();
        command(&f.source, &["add", "."]);
        command(&f.source, &["commit", "-qm", "unprofiled"]);
        command(&f.source, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        let old = command(&f.source, &["rev-parse", "HEAD"]);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(
            api.current(&f.c, &old).unwrap().unwrap().1,
            "New skill missing from activation profile"
        );
        assert!(load_state(&f.c).unwrap().pending.is_empty());
        fs::write(
            f.source.join("contracts/skill-activation.txt"),
            "old\nnew\n",
        )
        .unwrap();
        command(&f.source, &["add", "."]);
        command(&f.source, &["commit", "-qm", "profile"]);
        command(&f.source, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        let fixed = command(&f.source, &["rev-parse", "HEAD"]);
        install(&f);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.current(&f.c, &fixed).unwrap().unwrap().0, "success");
        assert_eq!(api.current(&f.c, &old).unwrap().unwrap().0, "failure");
    }
    #[test]
    fn github_status_uses_latest_matching_context_and_verifies_actor() {
        let f = fixture();
        let fake = f.root.join("fake-gh.sh");
        let entry = |state: &str, actor: &str| json!({"context":f.c.context,"state":state,"description":"known","creator":{"login":actor},"url":format!("https://api.github.com/repos/owner/repo/statuses/{}",f.c.baseline)});
        let mut another_context = entry("failure", "fixture");
        another_context["context"] = json!("harness/local-skill-discovery/another-target");
        let data = json!([
            another_context,
            entry("success", "fixture"),
            entry("failure", "fixture")
        ])
        .to_string();
        fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", data)).unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(
            current_status(&f.c, &fake, &f.c.baseline)
                .unwrap()
                .unwrap()
                .0,
            "success"
        );
        let data = json!([entry("success", "another-user")]).to_string();
        fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' '{}'\n", data)).unwrap();
        assert!(current_status(&f.c, &fake, &f.c.baseline).is_err());
    }
    #[test]
    fn github_command_posts_and_reconciles_an_ambiguous_write() {
        let f = fixture();
        let fake = f.root.join("fake-gh.sh");
        let status = f.root.join("status.json");
        let writes = f.root.join("writes");
        fs::write(&status, "[]").unwrap();
        let entry = json!([{"context":f.c.context,"state":"success","description":"verified","creator":{"login":"fixture"},"url":format!("https://api.github.com/repos/owner/repo/statuses/{}",f.c.baseline)}]);
        let script = format!(
            "#!/bin/sh\nif [ \"$2\" = --method ]; then\n  [ \"$3\" = POST ] || exit 2\n  [ \"$4\" = repos/owner/repo/statuses/{} ] || exit 3\n  [ \"$6\" = state=success ] || exit 4\n  [ \"$8\" = context={} ] || exit 5\n  [ \"${{10}}\" = description=verified ] || exit 6\n  printf '%s\\n' '{}' > '{}'\n  printf x >> '{}'\n  exit 1\nfi\ncat '{}'\n",
            f.c.baseline, f.c.context, entry, status.display(), writes.display(), status.display()
        );
        fs::write(&fake, script).unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o700)).unwrap();
        let api = GitHub(&fake);
        let first = publish(&f.c, &api, &f.c.baseline, "success", "verified").unwrap_err();
        assert_eq!(
            first.to_string(),
            "command failed: exit status: 1",
            "{first:?}"
        );
        assert_eq!(fs::read(&writes).unwrap(), b"x");
        publish(&f.c, &api, &f.c.baseline, "success", "verified").unwrap();
        assert_eq!(fs::read(&writes).unwrap(), b"x");
    }
    #[test]
    fn ambiguous_status_write_reconciles_before_replaying() {
        let f = fixture();
        let api = FakeApi::new(&f);
        let new = add_skill(&f);
        install(&f);
        api.ambiguous.set(true);
        assert!(poll(&f.c, &f.codex, &api).is_err());
        assert_eq!(load_state(&f.c).unwrap().last, f.c.baseline);
        assert_eq!(api.posts.get(), 1);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.posts.get(), 1);
        assert_eq!(load_state(&f.c).unwrap().last, new);
    }
    #[test]
    fn superseded_replay_preserves_absence_and_pending_failure() {
        for pending in [false, true] {
            let f = fixture();
            let api = FakeApi::new(&f);
            let first = add_skill(&f);
            if pending {
                poll(&f.c, &f.codex, &api).unwrap();
                assert!(load_state(&f.c).unwrap().held.contains_key(&first));
            }
            let prior = api.current(&f.c, &first).unwrap();
            assert_eq!(
                prior.as_ref().map(|s| s.0.as_str()),
                pending.then_some("failure")
            );
            let posts = api.posts.get();
            fs::write(f.source.join("skills/new/SKILL.md"), "replacement").unwrap();
            command(&f.source, &["commit", "-qam", "replace"]);
            command(&f.source, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
            let tip = command(&f.source, &["rev-parse", "HEAD"]);
            install(&f);
            api.superseded.replace(Some(first.clone()));
            api.bad_actor.set(true);
            assert!(poll(&f.c, &f.codex, &api).is_err());
            assert_eq!(
                load_state(&f.c).unwrap().last,
                if pending { &first } else { &f.c.baseline }.as_str()
            );
            api.bad_actor.set(false);
            api.conflict.set(true);
            assert!(poll(&f.c, &f.codex, &api).is_err());
            assert_eq!(api.posts.get(), posts);
            assert_eq!(
                load_state(&f.c).unwrap().last,
                if pending {
                    first.as_str()
                } else {
                    f.c.baseline.as_str()
                }
            );
            api.conflict.set(false);
            poll(&f.c, &f.codex, &api).unwrap();
            let state = load_state(&f.c).unwrap();
            assert_eq!(state.last, tip);
            assert!(state.pending.is_empty() && state.held.is_empty() && state.retries.is_empty());
            assert_eq!(api.current(&f.c, &first).unwrap(), prior);
            assert_eq!(api.current(&f.c, &tip).unwrap().unwrap().0, "success");
            poll(&f.c, &f.codex, &api).unwrap();
            assert_eq!(api.posts.get(), posts + 1);
        }
    }
    #[test]
    fn backlog_progress_is_ordered_and_bounded() {
        let f = fixture();
        let api = FakeApi::new(&f);
        let first = add_skill(&f);
        install(&f);
        for i in 0..3 {
            fs::write(f.source.join("note"), i.to_string()).unwrap();
            command(&f.source, &["add", "note"]);
            command(&f.source, &["commit", "-qm", "note"]);
        }
        command(&f.source, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        let head = command(&f.source, &["rev-parse", "HEAD"]);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.statuses.borrow().len(), 2);
        assert_eq!(api.current(&f.c, &first).unwrap().unwrap().0, "success");
        assert_ne!(load_state(&f.c).unwrap().last, head);
        poll(&f.c, &f.codex, &api).unwrap();
        assert_eq!(api.statuses.borrow().len(), 4);
        assert_eq!(load_state(&f.c).unwrap().last, head);
    }
    #[test]
    fn unavailable_actor_and_corrupt_state_never_advance() {
        let f = fixture();
        let api = FakeApi::new(&f);
        add_skill(&f);
        api.bad_actor.set(true);
        assert!(poll(&f.c, &f.codex, &api).is_err());
        assert_eq!(api.posts.get(), 0);
        assert!(!f.c.state_dir.join("state.json").exists());
        fs::write(f.c.state_dir.join("state.json"), "invalid").unwrap();
        assert!(poll(&f.c, &f.codex, &api).is_err());
        assert_eq!(api.posts.get(), 0);
    }
    #[test]
    fn lock_excludes_concurrent_monitor() {
        let f = fixture();
        let _lock = Lock::acquire(&f.c.state_dir).unwrap();
        assert!(Lock::acquire(&f.c.state_dir).is_err());
    }
    #[test]
    fn rewritten_remote_cannot_skip_history() {
        let f = fixture();
        let api = FakeApi::new(&f);
        let first = add_skill(&f);
        install(&f);
        poll(&f.c, &f.codex, &api).unwrap();
        command(&f.source, &["checkout", "--orphan", "replacement"]);
        command(
            &f.source,
            &["commit", "--allow-empty", "-qm", "new history"],
        );
        command(
            &f.source,
            &["push", "-q", "--force", "origin", "HEAD:refs/heads/main"],
        );
        assert!(poll(&f.c, &f.codex, &api).is_err());
        assert_eq!(load_state(&f.c).unwrap().last, first);
    }
}

// Only inspect the failed package. Never follow symlinks or read file contents here.
// On an unavailable or oversized inventory, fall back to bounded timed retries.
fn inventory_key(c: &Config, head: &str, name: &str) -> Result<String> {
    use std::os::unix::ffi::OsStrExt;
    let mut digest = Sha256::new();
    digest.update(head);
    for root in std::iter::once(&c.installed).chain(c.discovery.extra.keys()) {
        let mut todo = vec![root.join(name)];
        let mut count = 0;
        while let Some(path) = todo.pop() {
            digest.update(path.as_os_str().as_bytes());
            digest.update([0]);
            let m = match fs::symlink_metadata(&path) {
                Ok(meta) => meta,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    digest.update([0]);
                    continue;
                }
                Err(e) => return Err(e.into()),
            };
            digest.update([1]);
            for n in [
                m.dev(),
                m.ino(),
                m.len(),
                m.mode() as u64,
                m.mtime() as u64,
                m.mtime_nsec() as u64,
                m.ctime() as u64,
                m.ctime_nsec() as u64,
            ] {
                digest.update(n.to_le_bytes())
            }
            if m.is_dir() {
                let mut children = vec![];
                for child in fs::read_dir(&path)? {
                    count += 1;
                    if count > 256 {
                        return Err("inventory too large to watch".into());
                    }
                    children.push(child?.path());
                }
                children.sort();
                todo.extend(children);
            }
        }
    }
    Ok(format!("{:x}", digest.finalize()))
}
impl State {
    fn record(&mut self, commit: &str, retry: Retry, now: u64, key: &str) {
        self.held.remove(commit);
        match retry {
            Retry::Transient => self.schedule(commit, now, key),
            Retry::None => {
                self.retries.remove(commit);
            }
            Retry::Inventory(name, fingerprint) => {
                self.retries.remove(commit);
                self.pending.push(commit.to_owned());
                self.held.insert(commit.to_string(), (name, fingerprint));
            }
        }
    }

    fn schedule(&mut self, commit: &str, now: u64, key: &str) {
        let delay = self
            .retries
            .get(commit)
            .filter(|(_, _, old)| old == key)
            .map_or(300, |(d, _, _)| (2 * d).min(21600));
        self.retries.insert(
            commit.to_string(),
            (delay, now.saturating_add(delay), key.to_string()),
        );
        self.pending.push(commit.to_string());
    }
    fn due(&self, c: &Config, now: u64, key: &str) -> Option<usize> {
        let mut watched = BTreeMap::new();
        self.pending.iter().position(|id| {
            if let Some((name, expected)) = self.held.get(id) {
                let current = watched
                    .entry(name)
                    .or_insert_with(|| inventory_key(c, key, name).ok());
                return current.as_ref() != Some(expected);
            }
            self.retries.get(id).map_or(true, |(delay, next, old)| {
                old != key || now >= *next || now.saturating_add(*delay) < *next
            })
        })
    }
}
fn poll(c: &Config, codex: &Path, api: &impl StatusApi) -> Result<()> {
    let mut state = load_state(c)?;
    let head = api.head(c)?;
    if !sha(&head) {
        return Err("invalid remote branch identity".into());
    }
    let commits = api.next(c, &state.last, &head)?;
    if commits.len() > MAX_PER_RUN || commits.iter().any(|s| !sha(s)) {
        return Err("backlog exceeds limit or is malformed".into());
    }
    if commits.is_empty() && head != state.last {
        return Err("release branch history gap".into());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let key = &head;
    let due = state.due(c, now, key);
    if !commits.is_empty() || due.is_some() {
        api.verify_actor(c)?;
    }
    if let Some(index) = due {
        let commit = state.pending[index].clone();
        let retry = resolve(c, api, codex, &commit, &head)?;
        state.pending.remove(index);
        state.record(&commit, retry, now, key);
        save_state(c, &state)?;
    }
    for commit in commits.iter().take(MAX_PER_RUN) {
        if state.pending.len() >= MAX_PENDING {
            return Err("pending discovery queue full; manual reconciliation required".into());
        }
        let retry = resolve(c, api, codex, commit, &head)?;
        state.record(commit, retry, now, key);
        state.last = commit.to_owned();
        save_state(c, &state)?;
    }
    if !c.state_dir.join("state.json").exists() {
        save_state(c, &state)?;
    }
    if state.last != head {
        eprintln!("additional commits remain for later polling");
    }
    Ok(())
}
