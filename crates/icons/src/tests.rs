use super::*;

fn name_of(icon: Icon) -> String {
    assert!(str::from_utf8(icon.svg).unwrap().contains("<svg"));
    icon.name.to_owned()
}

#[test]
fn picks_the_icons_of_files_and_folders() {
    let icons = Icons::load().unwrap();
    let expected = [
        ("main.rs", "rust"),
        ("src/MAIN.RS", "rust"),
        ("", "file"),
        ("Cargo.toml", "cargo"),
        ("Cargo.lock", "cargo-lock"),
        ("go.sum", "go-module-lock"),
        ("other.lock", "lock"),
        ("other.toml", "toml"),
        ("button.test.tsx", "test-react"),
        (".env.production.local", "env"),
        ("vite.config.ts", "vite"),
        ("deploy.ts", "typescript"),
        ("unknown.zzz", "file"),
    ];
    for (path, name) in expected {
        assert_eq!(name_of(icons.file(path.as_ref())), name, "{path}");
    }
    let expected = [
        ("src", false, "folder-src"),
        ("src", true, "folder-src-open"),
        (".github", false, "folder-github"),
        (".github/actions", false, "folder-actions"),
        (".github/workflows", false, "folder-workflows"),
        ("out", false, "folder-dist"),
        ("__tests__", false, "folder-tests"),
        ("payment-service", false, "folder-services"),
        ("chapter-12", false, "folder-books"),
        ("Téléchargements", false, "folder-downloads"),
        ("unknown", false, "folder"),
        ("unknown", true, "folder-open"),
    ];
    for (path, is_open, name) in expected {
        let icon = icons.folder(path.as_ref(), is_open);
        assert_eq!(name_of(icon), name, "{path}");
    }
    let mut drawings = HashMap::new();
    for (name, svg) in &icons.svgs {
        assert_eq!(drawings.insert(svg, name), None, "{name} is drawn twice");
    }
}

#[test]
fn rules_match_names_prefixes_suffixes_and_parents() {
    let rules = br#"[
        {"icon": "name", "names": ["Dockerfile"]},
        {"icon": "parent", "names": ["ci/Dockerfile"]},
        {"icon": "prefix", "prefixes": ["docker"]},
        {"icon": "long-prefix", "prefixes": ["docker-compose"]},
        {"icon": "suffix", "suffixes": [".json"]},
        {"icon": "long-suffix", "suffixes": [".tf.json"]}
    ]"#;
    let rules = Rules::new(serde_json::from_slice(rules).unwrap());
    let expected = [
        ("dockerfile", Some("name")),
        ("CI/DOCKERFILE", Some("parent")),
        ("docker.json", Some("prefix")),
        ("docker-compose.json", Some("long-prefix")),
        ("a.json", Some("suffix")),
        ("a.tf.json", Some("long-suffix")),
        ("\u{e9}.json", Some("suffix")),
        ("unknown", None),
    ];
    for (path, icon) in expected {
        let rule = rules.find(path.as_ref());
        assert_eq!(rule.map(|rule| rule.icon.as_str()), icon, "{path}");
    }
}

#[test]
fn reports_a_missing_file() {
    assert!(read("svgs/missing.svg").is_err());
}
