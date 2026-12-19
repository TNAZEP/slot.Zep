use slot_store::{read_slot_state, write_slot_state, Language, SlotState};

#[test]
fn missing_or_unrecognised_languages_keep_other_preferences() {
    let d = tempfile::tempdir().unwrap();
    let state = SlotState {
        language: Language::Japanese,
        nickname: "Test".into(),
        ..Default::default()
    };
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    write_slot_state(d.path(), &state).unwrap();
    let path = d.path().join("Config/slot.state");
    let saved = std::fs::read_to_string(&path).unwrap();
    for line in ["", "language=unknown"] {
        std::fs::write(&path, saved.replace("language=ja", line)).unwrap();
        let loaded = read_slot_state(d.path());
        assert_eq!(loaded.language, Language::English);
        assert_eq!(loaded.nickname, "Test");
    }
}
