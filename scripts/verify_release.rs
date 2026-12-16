//! Read-only release and installed-package gates; existing integrity checks remain required.
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

#[path = "skill_profiles.rs"]
pub mod skill_profiles;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .arg("--no-replace-objects")
        .args(args)
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        return Err(format!("Git baseline check failed ({args:?}): {}", output.status).into());
    }
    Ok(output.stdout)
}

fn version(path: &Path) -> Result<u16> {
    let name = path.file_name().ok_or("invalid snapshot path")?;
    let name = name.to_string_lossy();
    let digits = name.strip_prefix('v').and_then(|s| s.strip_suffix(".md"));
    let digits = digits.ok_or("invalid snapshot name")?;
    if digits.len() != 3 || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return Err("invalid snapshot version".into());
    }
    Ok(digits.parse()?)
}

pub fn release(root: &Path, baseline: &str) -> Result<()> {
    if baseline.is_empty() || baseline.starts_with('-') {
        return Err("explicit trusted baseline required".into());
    }
    let commit = String::from_utf8(git(
        root,
        &["rev-parse", "--verify", &format!("{baseline}^{{commit}}")],
    )?)?;
    let commit = commit.trim();
    git(root, &["merge-base", "--is-ancestor", commit, "HEAD"])?;
    let tree = format!("{commit}:agents/versions");
    let historical = String::from_utf8(git(root, &["ls-tree", "-r", "--name-only", &tree])?)?;
    let mut previous = 0;
    for path in historical.lines() {
        let path = format!("agents/versions/{path}");
        previous = previous.max(version(Path::new(&path))?);
        let local = root.join(&path);
        if !fs::symlink_metadata(&local)?.file_type().is_file()
            || fs::read(&local)? != git(root, &["show", &format!("{commit}:{path}")])?
        {
            return Err(format!("historical snapshot changed: {path}").into());
        }
    }
    if previous == 0 {
        return Err("trusted baseline has no policy snapshots".into());
    }
    let mut latest = 0;
    for entry in fs::read_dir(root.join("agents/versions"))? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            return Err("snapshots must be regular files".into());
        }
        latest = latest.max(version(&entry.path())?);
    }
    if latest > previous + 1 {
        return Err("release must append only the next policy version".into());
    }
    let index = fs::read_to_string(root.join("agents/README.md"))?;
    let current: Vec<_> = index
        .lines()
        .filter(|line| line.starts_with("| [`v") && line.contains(" | Current |"))
        .collect();
    if current.len() != 1
        || !current[0].starts_with(&format!(
            "| [`v{latest:03}`](versions/v{latest:03}.md) | Current |"
        ))
    {
        return Err("Current must identify the latest policy snapshot".into());
    }
    Ok(())
}

pub fn package(root: &Path) -> Result<BTreeMap<PathBuf, Vec<u8>>> {
    if !root.symlink_metadata()?.is_dir() {
        return Err(format!("invalid package directory: {}", root.display()).into());
    }
    let mut files = BTreeMap::new();
    let (mut entries, mut bytes) = (0, 0);
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let full = entry.path();
            let path = full.strip_prefix(root)?.to_path_buf();
            entries += 1;
            if entries > 256 || path.components().count() > 16 {
                return Err("skill package inventory limit exceeded".into());
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(full);
            } else if kind.is_file() {
                #[cfg(unix)]
                if requires_execution(&path) {
                    use std::os::unix::fs::PermissionsExt;
                    if entry.metadata()?.permissions().mode() & 0o100 == 0 {
                        return Err(format!(
                            "script needs owner execute permission: {}",
                            full.display()
                        )
                        .into());
                    }
                }
                let mut data = Vec::new();
                fs::File::open(full)?
                    .take(16 * 1024 * 1024 - bytes + 1)
                    .read_to_end(&mut data)?;
                bytes += data.len() as u64;
                if bytes > 16 * 1024 * 1024 {
                    return Err("skill package byte limit exceeded".into());
                }
                files.insert(path, data);
            } else {
                return Err(format!("unsupported package entry: {}", full.display()).into());
            }
        }
    }
    if !files.contains_key(Path::new("SKILL.md")) {
        return Err(format!("missing SKILL.md in {}", root.display()).into());
    }
    Ok(files)
}

pub fn skills(root: &Path, installed: Option<&Path>) -> Result<()> {
    verify_packages(root, installed, skill_profiles::CORE)
}

pub fn requires_execution(path: &Path) -> bool {
    path.starts_with("scripts")
        && (path.extension().is_some_and(|ext| ext == "sh")
            || path == Path::new("scripts/validate_scene.py"))
}

/// Only the supplied roots participate. Missing roots and ambiguous matches
/// cannot establish parity, even when both copies have identical bytes.
pub fn resolve_installed(roots: &[&Path], name: &str) -> Result<PathBuf> {
    if !skill_profiles::valid_name(name) || !(1..=2).contains(&roots.len()) {
        return Err("invalid skill name or trusted root count".into());
    }
    let mut found = None;
    for root in roots {
        if !root.metadata()?.is_dir() {
            return Err("invalid installation root".into());
        }
        let path = root.join(name);
        match path.symlink_metadata() {
            Ok(meta) if !meta.is_dir() => {
                return Err(format!("invalid installed directory: {name}").into())
            }
            Ok(_) if found.is_some() => {
                return Err(format!("duplicate installed skill: {name}").into())
            }
            Ok(_) => found = Some(path),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.into()),
        }
    }
    found.ok_or_else(|| format!("missing installed skill: {name}").into())
}

type Files = BTreeMap<PathBuf, Vec<u8>>;

fn require_file(files: &Files, path: &str) -> Result<()> {
    if files.get(Path::new(path)).map_or(true, Vec::is_empty) {
        return Err(format!("missing or empty skill dependency: {path}").into());
    }
    Ok(())
}

fn check_links(files: &Files, source: &Path, text: &str) -> Result<()> {
    for link in text.split("](").skip(1) {
        let target = link.split_once(')').ok_or("unfinished Markdown link")?.0;
        let path = target.split('#').next().unwrap();
        if path.is_empty() || path.starts_with("https://") || path.starts_with("http://") {
            continue;
        }
        let resolved = source
            .parent()
            .unwrap()
            .join(path.strip_prefix("./").unwrap_or(path));
        require_file(files, resolved.to_str().ok_or("invalid link path")?)?;
    }
    Ok(())
}

// The registry uses a deliberately small frontmatter dialect. Reject new
// structures until the release guard understands their semantics.
pub fn validate_skill(name: &str, files: &Files) -> Result<()> {
    let doc = std::str::from_utf8(files.get(Path::new("SKILL.md")).ok_or("missing SKILL.md")?)?;
    let mut lines = doc.lines();
    if lines.next() != Some("---") || lines.next() != Some(&format!("name: {name}")) {
        return Err("invalid frontmatter or mismatched name".into());
    }
    let desc = lines
        .next()
        .and_then(|s| s.strip_prefix("description: "))
        .ok_or("missing description")?
        .trim();
    let value = if desc.starts_with('"') {
        desc.strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .filter(|s| !s.contains('"'))
            .ok_or("invalid quoted description")?
    } else {
        if desc.starts_with(['#', '[', '{', '|', '>', '\'', '*', '&', '!'])
            || desc.contains(": ")
            || desc.contains(" #")
            || matches!(desc, "null" | "~" | "false" | "true")
        {
            return Err("invalid description scalar".into());
        }
        desc
    };
    if value.trim().is_empty() {
        return Err("empty description".into());
    }
    let mut end = lines.next();
    if end == Some("metadata:") {
        lines
            .next()
            .and_then(|s| s.strip_prefix("  short-description: "))
            .filter(|s| !s.trim().is_empty())
            .ok_or("invalid metadata")?;
        end = lines.next();
    }
    if end == Some("references:") {
        let mut count = 0;
        end = lines.next();
        while let Some(reference) = end.and_then(|s| s.strip_prefix("  - ")) {
            if !skill_profiles::valid_name(reference) {
                return Err("invalid reference".into());
            }
            require_file(files, &format!("references/{reference}.md"))?;
            count += 1;
            end = lines.next();
        }
        if count == 0 {
            return Err("empty references".into());
        }
    }
    if end != Some("---") || !lines.any(|s| !s.trim().is_empty()) {
        return Err("invalid frontmatter or empty skill body".into());
    }
    check_links(files, Path::new("SKILL.md"), doc)?;
    for (path, bytes) in files {
        if path.starts_with("references") && path.extension().is_some_and(|ext| ext == "md") {
            check_links(files, path, std::str::from_utf8(bytes)?)?;
        }
    }
    for token in doc.split(|c: char| !(c.is_ascii_alphanumeric() || "-_./".contains(c))) {
        let path = token.trim_end_matches('.').trim_start_matches('/');
        let path = path.strip_prefix("./").unwrap_or(path);
        if (path.starts_with("references/") || path.starts_with("scripts/")) && !path.ends_with('/')
        {
            require_file(files, path)?;
        }
    }
    if matches!(name, "ns" | "tiered-reasoning" | "scrutiny") {
        let yaml = std::str::from_utf8(
            files
                .get(Path::new("agents/openai.yaml"))
                .ok_or("missing invocation policy")?,
        )?;
        let mut lines = yaml.lines();
        if yaml.matches("policy:").count() != 1
            || yaml.matches("allow_implicit_invocation").count() != 1
            || !lines.any(|l| l == "policy:")
            || lines.next() != Some("  allow_implicit_invocation: false")
            || lines.any(|l| !l.trim().is_empty())
        {
            return Err("explicit invocation required".into());
        }
    }
    Ok(())
}

fn registry(root: &Path, profiles: &skill_profiles::Profiles) -> Result<()> {
    let names: std::collections::BTreeSet<_> =
        profiles.values().flatten().map(String::as_str).collect();
    let mut unseen = names.clone();
    for entry in fs::read_dir(root.join("skills"))? {
        let entry = entry?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "invalid skill filename")?;
        if !entry.file_type()?.is_dir() || !unseen.remove(name.as_str()) {
            return Err(format!("unexpected skill entry: {name}").into());
        }
    }
    if !unseen.is_empty() {
        return Err(format!("missing skill directories: {unseen:?}").into());
    }
    let mut missing = names;
    for line in fs::read_to_string(root.join("contracts/skill-provenance.tsv"))?.lines() {
        if line.starts_with('#') {
            continue;
        }
        let mut fields = line.split('\t');
        let name = fields.next().unwrap();
        if !missing.remove(name)
            || !matches!(
                fields.next(),
                Some("harness" | "unknown" | "imported" | "owner")
            )
            || fields.next().map_or(true, |s| s.trim().is_empty())
            || fields.next().is_some()
        {
            return Err(format!("invalid or duplicate provenance: {name}").into());
        }
    }
    if !missing.is_empty() {
        return Err(format!("missing provenance: {missing:?}").into());
    }
    Ok(())
}

pub fn verify_packages(root: &Path, installed: Option<&Path>, profile: &str) -> Result<()> {
    match installed {
        Some(path) => verify_roots(root, &[path], profile),
        None => verify_roots(root, &[], profile),
    }
}

pub fn verify_roots(root: &Path, roots: &[&Path], profile: &str) -> Result<()> {
    let profiles = skill_profiles::parse(&fs::read(root.join(skill_profiles::PATH))?)?;
    let selected = skill_profiles::select(&profiles, profile)?;
    registry(root, &profiles)?;
    for name in profiles.values().flatten() {
        let source = package(&root.join("skills").join(name))?;
        validate_skill(name, &source).map_err(|e| format!("{name}: {e}"))?;
        if !roots.is_empty()
            && selected.contains(name)
            && source != package(&resolve_installed(roots, name)?)?
        {
            return Err(format!("installed skill differs: {name}").into());
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<_> = env::args().collect();
    let result = match args.as_slice() {
        [_, mode, root, baseline] if mode == "release" => release(Path::new(root), baseline),
        [_, mode, root] if mode == "skills" => skills(Path::new(root), None),
        [_, mode, root, installed] if mode == "activation" => skills(Path::new(root), Some(Path::new(installed))),
        [_, mode, root, installed, profile] if mode == "activation" => verify_packages(Path::new(root), Some(Path::new(installed)), profile),
        [_, mode, root, first, profile, second] if mode == "activation" => verify_roots(Path::new(root), &[Path::new(first), Path::new(second)], profile),
        _ => Err("usage: verify_release release ROOT TRUSTED_BASE | skills ROOT | activation ROOT INSTALLED_ROOT [PROFILE [SECOND_ROOT]]".into()),
    };
    match result {
        Ok(()) => println!("{}: ok", args[1]),
        Err(error) => {
            eprintln!("verification failed: {error}");
            std::process::exit(1);
        }
    }
}
