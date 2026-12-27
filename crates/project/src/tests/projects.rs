use super::*;

fn folder_named(parent: &TempDir, name: &str) -> PathBuf {
    let folder = parent.path().canonicalize().unwrap().join(name);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn drafts_a_project_from_folders() {
    let parent = tempfile::tempdir().unwrap();
    let [api, web] = ["api", "web"].map(|name| folder_named(&parent, name));
    let inner = folder_named(&parent, "api/src");
    let file = parent.path().join("notes.txt");
    fs::write(&file, "").unwrap();

    let mut draft = Draft::default();
    assert_eq!(draft.finish().unwrap_err(), "Add at least one folder.");
    draft.add(&api).unwrap();
    draft.add(&web).unwrap();
    assert_eq!(draft.name(), "api");
    for (path, reason) in [
        (&api, "api is already in this project."),
        (&inner, "src is already inside api."),
        (&file, "notes.txt is not a folder."),
    ] {
        assert_eq!(draft.add(path).unwrap_err(), reason);
    }
    assert!(
        draft
            .add(parent.path())
            .unwrap_err()
            .contains("contains api")
    );
    assert!(draft.add(&parent.path().join("missing")).is_err());
    assert_eq!(draft.folders(), [api.clone(), web.clone()]);

    draft.remove(&api);
    assert_eq!(draft.name(), "web");
    draft.rename(" Atlas ");
    draft.add(&api).unwrap();
    draft.remove(&web);
    let saved = draft.finish().unwrap();
    assert_eq!((saved.name.as_str(), saved.folders), ("Atlas", vec![api]));
    draft.rename("  ");
    assert_eq!(draft.finish().unwrap_err(), "Name the project.");
}

#[test]
fn saves_projects_and_reads_them_again() {
    let parent = tempfile::tempdir().unwrap();
    let settings = parent.path().join("settings");
    let library = Library::new(&settings);
    assert_eq!(library.read().unwrap(), []);
    let [first, second] = ["Atlas", "Été 🌞"].map(|name| SavedProject {
        name: name.into(),
        folders: vec![folder_named(&parent, name)],
        chats: Vec::new(),
    });
    library.add(first.clone()).unwrap();
    library.add(second.clone()).unwrap();
    let saved = [first.clone(), second];
    assert_eq!(library.read().unwrap(), saved);
    let error = library.add(first.clone()).unwrap_err();
    assert_eq!(error.to_string(), "A project named Atlas already exists.");
    assert_eq!(library.read().unwrap(), saved);

    let changed = library.add_chat("Été 🌞").unwrap();
    assert_eq!([changed[0].chats.len(), changed[1].chats.len()], [0, 1]);
    assert_eq!(library.read().unwrap(), changed);
    assert!(library.add_chat("missing").is_err());

    let file = settings.join("projects.json");
    let old = r#"[{"name": "Old", "folders": []}]"#;
    fs::write(&file, old).unwrap();
    assert_eq!(library.read().unwrap()[0].chats, []);
    fs::write(&file, "broken").unwrap();
    assert!(library.add(first).unwrap_err().to_string().contains("read"));
    assert_eq!(fs::read_to_string(&file).unwrap(), "broken");
}

#[test]
fn saves_the_layout_apart_from_the_projects() {
    let settings = tempfile::tempdir().unwrap();
    let library = Library::new(settings.path());
    assert_eq!(library.read_layout().unwrap(), None);
    let mut layout = SavedLayout::default();
    layout.left.width = 300.5;
    library.save_layout(&layout).unwrap();
    assert_eq!(library.read_layout().unwrap(), Some(layout));
    assert_eq!(library.read().unwrap(), []);
    fs::write(settings.path().join("layout.json"), "broken").unwrap();
    assert!(library.read_layout().is_err() && library.read().is_ok());
}

#[test]
fn opens_several_folders_as_one_project() {
    let (api, web) = (sample_folder(), sample_folder());
    for folder in [&api, &web] {
        fs::remove_dir(folder.path().join(".git")).unwrap();
        git(folder, &["init"]);
        git(folder, &["add", "a.txt"]);
        git(folder, &["commit", "-m", "first"]);
    }
    let saved = SavedProject {
        name: "Atlas".into(),
        folders: vec![api.path().into(), web.path().into()],
        chats: Vec::new(),
    };
    let mut project = Project::open_saved(&saved).unwrap();
    assert_eq!(project.name(), "Atlas");
    let [api_name, web_name] = [&api, &web].map(|it| directory::name(it.path()));
    let listed = [(&*api_name, 0), ("a.txt", 1), (&*web_name, 0), ("a.txt", 1)];
    assert_eq!(names(&project), listed);

    fs::write(web.path().join("a.txt"), "edited").unwrap();
    let changes = Changes::read(project.folders());
    let files = changes.read_files(Whitespace::Compared, &[]);
    let edited = web.path().canonicalize().unwrap().join("a.txt");
    assert!(files.iter().any(|file| file.path == edited));
    let shown = Path::new(&web_name).join("a.txt");
    assert_eq!(project.relative(&edited), Some(shown.as_path()));
    assert_eq!(project.relative(Path::new("/elsewhere")), None);

    project.toggle_directory(0).unwrap();
    assert_eq!(names(&project).len(), 3);
    fs::remove_dir_all(web.path()).unwrap();
    assert!(Project::open_saved(&saved).is_err());
}
