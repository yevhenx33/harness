#[allow(dead_code)]
#[path = "../scripts/verify_release.rs"]
mod guard;
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("harness-guard-{}-{id}", std::process::id());
        let root = std::env::temp_dir().join(name);
        fs::create_dir(&root).unwrap();
        let fixture = Self(root);
        fixture.write("agents/versions/v001.md", "first");
        fixture.write("agents/versions/v002.md", "second");
        fixture.current(2);
        for args in [
            &["init", "-q"][..],
            &["config", "user.name", "Fixture"],
            &["config", "user.email", "fixture@example.invalid"],
            &["add", "."],
            &["commit", "-qm", "baseline"],
            &["branch", "baseline"],
        ] {
            fixture.git(args);
        }
        fixture
    }
    fn git(&self, args: &[&str]) {
        let options = [
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgsign=false",
        ];
        let output = Command::new("git")
            .args(options)
            .args(args)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .current_dir(&self.0)
            .output()
            .unwrap();
        assert!(output.status.success(), "Git fixture failed: {output:?}");
    }
    fn write(&self, path: &str, value: &str) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value).unwrap();
    }
    fn current(&self, number: u16) {
        let row = format!("| [`v{number:03}`](versions/v{number:03}.md) | Current |\n");
        self.write("agents/README.md", &row);
    }
    fn skill(&self) {
        self.write("contracts/skill-activation.txt", "sample\n");
        self.write(
            "contracts/skill-provenance.tsv",
            "sample\tunknown\tfixture\n",
        );
        for prefix in ["skills", "installed"] {
            self.write(
                &format!("{prefix}/sample/SKILL.md"),
                "---\nname: sample\ndescription: Fixture\n---\nRead references/owner.md.",
            );
            self.write(&format!("{prefix}/sample/agents/openai.yaml"), "metadata");
            self.write(&format!("{prefix}/sample/references/owner.md"), "invariant");
        }
    }
    fn installed(&self) -> PathBuf {
        self.0.join("installed")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn unchanged_and_next_release_pass() {
    let f = Fixture::new();
    guard::release(&f.0, "baseline").unwrap();
    f.write("agents/versions/v003.md", "third");
    f.current(3);
    guard::release(&f.0, "baseline").unwrap();
}
#[test]
fn rollback_and_multiple_new_versions_fail() {
    let f = Fixture::new();
    f.current(1);
    assert!(guard::release(&f.0, "baseline").is_err());
    f.write("agents/versions/v003.md", "third");
    f.write("agents/versions/v004.md", "fourth");
    f.current(4);
    assert!(guard::release(&f.0, "baseline").is_err());
}
#[test]
fn historical_rewrite_and_removal_fail() {
    let f = Fixture::new();
    f.write("agents/versions/v001.md", "rewritten");
    assert!(guard::release(&f.0, "baseline").is_err());
    fs::remove_file(f.0.join("agents/versions/v001.md")).unwrap();
    assert!(guard::release(&f.0, "baseline").is_err());
}
#[test]
fn unavailable_or_unrelated_baseline_fails() {
    let f = Fixture::new();
    for baseline in ["", "--help", "missing"] {
        assert!(guard::release(&f.0, baseline).is_err());
    }
    f.git(&["checkout", "--orphan", "unrelated"]);
    f.git(&["commit", "-qm", "unrelated"]);
    assert!(guard::release(&f.0, "baseline").is_err());
}
#[test]
fn packages_require_every_file_and_reject_drift() {
    let f = Fixture::new();
    f.skill();
    guard::skills(&f.0, Some(&f.installed())).unwrap();
    for path in [
        "SKILL.md",
        "agents/openai.yaml",
        "references/owner.md",
        "extra.txt",
    ] {
        let target = f.installed().join("sample").join(path);
        let previous = fs::read(&target).ok();
        fs::write(&target, "drift").unwrap();
        assert!(guard::skills(&f.0, Some(&f.installed())).is_err(), "{path}");
        fs::remove_file(&target).unwrap();
        if let Some(previous) = previous {
            assert!(guard::skills(&f.0, Some(&f.installed())).is_err());
            fs::write(target, previous).unwrap();
        }
    }
    assert!(guard::skills(&f.0, Some(&f.0.join("missing"))).is_err());
}

#[test]
fn package_resource_limits_fail_closed() {
    let f = Fixture::new();
    f.skill();
    let installed = f.installed();
    let big = fs::File::create(f.installed().join("sample/large")).unwrap();
    big.set_len(16 * 1024 * 1024 + 1).unwrap();
    let error = guard::skills(&f.0, Some(&installed)).unwrap_err();
    assert!(error.to_string().contains("limit"), "{error}");
    fs::remove_file(f.installed().join("sample/large")).unwrap();
    for n in 0..257 {
        f.write(&format!("installed/sample/{n}"), "");
    }
    let error = guard::skills(&f.0, Some(&installed)).unwrap_err();
    assert!(error.to_string().contains("limit"), "{error}");
}
#[test]
fn portable_default_and_project_opt_in_verify_different_installations() {
    let f = Fixture::new();
    f.skill();
    f.write(
        "contracts/skill-activation.txt",
        "sample\n[project]\nbound\n",
    );
    f.write(
        "contracts/skill-provenance.tsv",
        "sample\tunknown\tfixture\nbound\towner\tfixture\n",
    );
    f.write(
        "skills/bound/SKILL.md",
        "---\nname: bound\ndescription: Bound\n---\nRun.",
    );
    guard::skills(&f.0, None).unwrap();
    guard::skills(&f.0, Some(&f.installed())).unwrap();
    assert!(guard::verify_packages(&f.0, Some(&f.installed()), "project").is_err());
    f.write(
        "installed/bound/SKILL.md",
        "---\nname: bound\ndescription: Bound\n---\nRun.",
    );
    guard::verify_packages(&f.0, Some(&f.installed()), "project").unwrap();
    assert!(guard::verify_packages(&f.0, Some(&f.installed()), "unknown").is_err());
}

#[test]
fn invalid_profiles_and_nested_symlinks_fail() {
    let f = Fixture::new();
    f.skill();
    for profile in ["", "../sample\n", "sample\nsample\n"] {
        f.write("contracts/skill-activation.txt", profile);
        assert!(guard::skills(&f.0, None).is_err());
    }
    f.write("contracts/skill-activation.txt", "sample\n");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("SKILL.md", f.installed().join("sample/alias")).unwrap();
        assert!(guard::skills(&f.0, Some(&f.installed())).is_err());
    }
}

#[test]
fn inventory_requires_exact_source_and_origin_sets() {
    let f = Fixture::new();
    f.skill();
    guard::skills(&f.0, None).unwrap();
    for provenance in [
        "",
        "other\tunknown\tfixture",
        "sample\timported\t",
        "sample\tunknown\tx\nsample\towner\ty",
    ] {
        f.write("contracts/skill-provenance.tsv", provenance);
        assert!(guard::skills(&f.0, None).is_err());
    }
    f.skill();
    f.write(
        "skills/unlisted/SKILL.md",
        "---\nname: unlisted\ndescription: Extra\n---\nExtra.",
    );
    assert!(guard::skills(&f.0, None).is_err());
}

#[test]
fn malformed_identity_invocation_and_dependencies_fail() {
    let f = Fixture::new();
    f.skill();
    let mut files = guard::package(&f.0.join("skills/sample")).unwrap();
    for doc in [
        "---\nname: other\ndescription: Sample\n---\nBody",
        "---\nname: sample\ndescription: \"\"\n---\nBody",
        "---\nname: sample\ndescription: Sample\nname: other\n---\nBody",
        "---\nname: sample\ndescription: Sample\n---\n[missing](references/lost.md)",
        "---\nname: sample\ndescription: Sample\n---\nRun `scripts/missing.sh`",
        "---\nname: sample\ndescription: Sample\nreferences:\n  - lost\n---\nBody",
    ] {
        files.insert("SKILL.md".into(), doc.as_bytes().to_vec());
        assert!(guard::validate_skill("sample", &files).is_err(), "{doc}");
    }
    for name in ["ns", "scrutiny", "tiered-reasoning"] {
        files.insert(
            "SKILL.md".into(),
            format!("---\nname: {name}\ndescription: Sample\n---\nBody").into_bytes(),
        );
        for policy in [
            "",
            "policy:\n  allow_implicit_invocation: true",
            "policy:\n  allow_implicit_invocation: false\n  allow_implicit_invocation: true",
        ] {
            files.insert("agents/openai.yaml".into(), policy.as_bytes().to_vec());
            assert!(guard::validate_skill(name, &files).is_err());
        }
        files.insert(
            "agents/openai.yaml".into(),
            b"policy:\n  allow_implicit_invocation: false".to_vec(),
        );
        guard::validate_skill(name, &files).unwrap();
    }
}

#[test]
fn split_roots_accept_only_one_copy_per_selected_name() {
    let f = Fixture::new();
    f.skill();
    f.write("contracts/skill-activation.txt", "sample\nother\n");
    f.write(
        "contracts/skill-provenance.tsv",
        "sample\tunknown\tfixture\nother\tunknown\tfixture",
    );
    let doc = "---\nname: other\ndescription: Other\n---\nBody";
    f.write("skills/other/SKILL.md", doc);
    f.write("second/other/SKILL.md", doc);
    let first = f.installed();
    let second = f.0.join("second");
    let roots: &[&std::path::Path] = &[&first, &second];
    guard::verify_roots(&f.0, roots, "core").unwrap();
    assert!(guard::skills(&f.0, Some(&first)).is_err());
    assert!(guard::resolve_installed(roots, "../other").is_err());
    f.write("installed/other/SKILL.md", doc);
    assert!(guard::verify_roots(&f.0, roots, "core")
        .unwrap_err()
        .to_string()
        .contains("duplicate"));
}

#[cfg(unix)]
#[test]
fn equal_bytes_still_require_runnable_scripts() {
    use std::os::unix::fs::PermissionsExt;
    let f = Fixture::new();
    f.skill();
    for prefix in ["skills", "installed"] {
        let path = format!("{prefix}/sample/scripts/tool.sh");
        f.write(&path, "#!/bin/sh\n");
        fs::set_permissions(f.0.join(path), fs::Permissions::from_mode(0o700)).unwrap();
    }
    guard::skills(&f.0, Some(&f.installed())).unwrap();
    fs::set_permissions(
        f.installed().join("sample/scripts/tool.sh"),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    assert!(guard::skills(&f.0, Some(&f.installed())).is_err());
}

#[test]
fn profile_moves_and_retirements_need_no_package_edits() {
    use guard::skill_profiles::{changes, parse, transition};
    let old = parse(b"base\nout\ngone\n[extra]\nin\n").unwrap();
    let new = parse(b"base\nin\n[extra]\nout\n[new]\nopt\n").unwrap();
    let core = changes(&old, &new, "core").unwrap();
    assert_eq!(core.added, ["in".to_owned()].into());
    assert_eq!(core.retired, ["gone".to_owned(), "out".to_owned()].into());
    assert_eq!(
        transition(&old, &new, "core").unwrap(),
        (core.selected, core.added)
    );
    let extra = changes(&old, &new, "extra").unwrap();
    assert!(extra.added.is_empty());
    assert_eq!(extra.retired, ["gone".to_owned()].into());
    assert_eq!(
        changes(&old, &new, "new").unwrap().added,
        ["in".to_owned(), "opt".to_owned()].into()
    );
    assert!(changes(&new, &old, "new").is_err());
}

#[test]
fn nested_links_resolve_from_the_referring_file() {
    let f = Fixture::new();
    f.skill();
    f.write(
        "skills/sample/references/owner.md",
        "[detail](./detail.md#limits)",
    );
    assert!(guard::skills(&f.0, None).is_err());
    f.write("skills/sample/references/detail.md", "# Limits");
    guard::skills(&f.0, None).unwrap();
}
