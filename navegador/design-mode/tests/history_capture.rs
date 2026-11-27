use quimera_design_mode::{
    captures::{Drawing, Point, comparable, validate},
    history::scoped_file,
    inspection::Snapshot,
    store::Store,
};
fn setup() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    let store = Store::open(&dir.path().join("design.db")).unwrap();
    (dir, store)
}
fn page() -> Snapshot {
    Snapshot {
        session_id: "s".into(),
        url: "http://localhost/".into(),
        title: "Test".into(),
        width: 1000.,
        height: 700.,
        paint: vec![],
        elements: vec![],
        capabilities: vec![],
        screenshot: None,
        scroll_x: 0.,
        scroll_y: 0.,
        region: None,
    }
}
#[test]
fn history_restores_exact_file_and_refuses_later_changes() {
    let (dir, store) = setup();
    let file = dir.path().join("src/Button.svelte");
    std::fs::write(&file, "<button>Before</button>").unwrap();
    let operation = store
        .begin_operation("p", dir.path(), &["src/Button.svelte".into()], vec![])
        .unwrap();
    std::fs::write(&file, "<button>After</button>").unwrap();
    store
        .finish_operation("p", &operation.id, serde_json::json!({"tests":"passed"}))
        .unwrap();
    assert!(
        store
            .operation_diff("p", &operation.id)
            .unwrap()
            .contains("+<button>After</button>")
    );
    std::fs::write(&file, "independent change").unwrap();
    assert!(
        store
            .revert_operation("p", &operation.id, dir.path())
            .is_err()
    );
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "independent change"
    );
    std::fs::write(&file, "<button>After</button>").unwrap();
    store
        .revert_operation("p", &operation.id, dir.path())
        .unwrap();
    assert_eq!(
        std::fs::read_to_string(file).unwrap(),
        "<button>Before</button>"
    );
    assert!(
        store
            .revert_operation("p", &operation.id, dir.path())
            .is_err()
    );
}
#[test]
fn history_preflights_every_file_before_writing() {
    let (dir, store) = setup();
    for file in ["a.ts", "b.ts"] {
        std::fs::write(dir.path().join("src").join(file), "before").unwrap();
    }
    let op = store
        .begin_operation(
            "p",
            dir.path(),
            &["src/a.ts".into(), "src/b.ts".into()],
            vec![],
        )
        .unwrap();
    for file in ["a.ts", "b.ts"] {
        std::fs::write(dir.path().join("src").join(file), "after").unwrap();
    }
    store
        .finish_operation("p", &op.id, serde_json::Value::Null)
        .unwrap();
    std::fs::write(dir.path().join("src/b.ts"), "later").unwrap();
    assert!(store.revert_operation("p", &op.id, dir.path()).is_err());
    assert_eq!(
        std::fs::read_to_string(dir.path().join("src/a.ts")).unwrap(),
        "after"
    );
    assert!(store.operations("other").unwrap().is_empty());
}
#[test]
fn rejects_traversal_secrets_and_symlink_paths() {
    let (dir, _) = setup();
    for path in [
        "../escape.ts",
        "src/../../escape.ts",
        "/tmp/file.ts",
        ".env",
        ".git/config",
        "src/a/../b.ts",
        "src\\file.ts",
    ] {
        assert!(scoped_file(dir.path(), path).is_err(), "{path}");
    }
    #[cfg(unix)]
    {
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), dir.path().join("src/outside")).unwrap();
        assert!(scoped_file(dir.path(), "src/outside/file.ts").is_err());
    }
}
#[test]
fn captures_preserve_original_and_drawings_across_restart() {
    let (dir, store) = setup();
    let original = page();
    let drawing = Drawing {
        id: "rectangle".into(),
        tool: "rect".into(),
        points: vec![Point { x: 20., y: 20. }, Point { x: 200., y: 100. }],
        text: String::new(),
        color: "#ff0000".into(),
    };
    let capture = store
        .save_capture("p", original, vec![drawing], "Two columns".into())
        .unwrap();
    drop(store);
    let store = Store::open(&dir.path().join("design.db")).unwrap();
    let saved = store.captures("p").unwrap();
    assert_eq!(saved[0].id, capture.id);
    assert_eq!(saved[0].drawings[0].points[1].x, 200.);
    assert_eq!(saved[0].original.width, 1000.);
    assert!(store.captures("other").unwrap().is_empty());
    store.delete_capture("other", &capture.id).unwrap();
    assert_eq!(store.captures("p").unwrap().len(), 1);
}
#[test]
fn validates_drawing_data_and_comparison_state() {
    let invalid = Drawing {
        id: "x".into(),
        tool: "script".into(),
        points: vec![Point { x: f32::NAN, y: 0. }],
        text: String::new(),
        color: "red".into(),
    };
    assert!(validate(&[invalid]).is_err());
    let a = page();
    let mut b = a.clone();
    assert!(comparable(&a, &b));
    b.width = 800.;
    assert!(!comparable(&a, &b));
    b = a.clone();
    b.url.push_str("other");
    assert!(!comparable(&a, &b));
}
#[test]
fn empty_and_foreign_context_never_creates_artifacts() {
    let (dir, store) = setup();
    assert!(store.prepare_context("p", dir.path(), &[], &[]).is_err());
    assert!(
        store
            .prepare_context("p", dir.path(), &["foreign".into()], &[])
            .is_err()
    );
    assert!(!dir.path().join("docs").exists());
}

#[test]
fn context_uses_real_saved_capture_and_keeps_objective_under_fiber_limit() {
    let (dir, store) = setup();
    let capture = store
        .save_capture("p", page(), vec![], "Improve spacing".into())
        .unwrap();
    let prepared = store
        .prepare_context("p", dir.path(), &[], std::slice::from_ref(&capture.id))
        .unwrap();
    let path = prepared["path"].as_str().unwrap();
    assert!(dir.path().join(path).is_file());
    assert!(prepared["objective"].as_str().unwrap().chars().count() < 1200);
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join(path)).unwrap()).unwrap();
    assert_eq!(json["captures"][0]["id"], capture.id);
    assert_eq!(json["captures"][0]["user_instruction"], "Improve spacing");
    let original = json["captures"][0]["original"].as_str().unwrap();
    assert!(dir.path().join(original).is_file());
}

#[test]
fn visual_evidence_keeps_before_after_and_never_claims_automatic_design_approval() {
    let (dir, store) = setup();
    std::fs::write(dir.path().join("src/a.ts"), "before").unwrap();
    let before = store
        .save_capture("p", page(), vec![], "Before".into())
        .unwrap();
    let op = store
        .begin_operation("p", dir.path(), &["src/a.ts".into()], vec![])
        .unwrap();
    store.link_before_capture("p", &op.id, &before.id).unwrap();
    std::fs::write(dir.path().join("src/a.ts"), "after").unwrap();
    store
        .finish_operation("p", &op.id, serde_json::json!({"status":"VERIFIED"}))
        .unwrap();
    let after = store
        .save_capture("p", page(), vec![], "After".into())
        .unwrap();
    let finished = store
        .record_visual(
            "p",
            &op.id,
            &after.id,
            serde_json::json!([{"selector":"#save","exists":true}]),
        )
        .unwrap();
    assert_eq!(finished.verification["before_capture_id"], before.id);
    assert_eq!(finished.verification["after_capture_id"], after.id);
    assert_eq!(
        finished.verification["visual"]["requires_operator_review"],
        true
    );
    assert_eq!(
        finished.verification["visual"]["comparison"]["comparable"],
        true
    );
}

#[test]
fn interrupted_records_do_not_enable_unsafe_reversion() {
    let (dir, store) = setup();
    let path = dir.path().join("src/a.ts");
    std::fs::write(&path, "before").unwrap();
    let op = store
        .begin_operation("p", dir.path(), &["src/a.ts".into()], vec![])
        .unwrap();
    std::fs::write(&path, "independent changes after restart").unwrap();
    let closed = store
        .finish_operation(
            "p",
            &op.id,
            serde_json::json!({"status":"operator_closed","verified":false}),
        )
        .unwrap();
    assert_eq!(closed.status, "interrupted");
    assert!(store.revert_operation("p", &op.id, dir.path()).is_err());
    assert_eq!(
        std::fs::read_to_string(path).unwrap(),
        "independent changes after restart"
    );
}
