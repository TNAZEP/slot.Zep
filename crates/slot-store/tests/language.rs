use slot_store::{read_slot_state, write_slot_state, SlotState};

#[test]
fn migrate_zep_language_codes_without_losing_preferences() {
    let d = tempfile::tempdir().unwrap();
    let state = SlotState {
        language: "日本語".into(),
        nickname: "Test".into(),
        ..Default::default()
    };
    std::fs::create_dir_all(d.path().join("Config")).unwrap();
    write_slot_state(d.path(), &state).unwrap();
    let path = d.path().join("Config/slot.state");
    let saved = std::fs::read_to_string(&path).unwrap();
    for (line, expected) in [
        ("", ""),
        ("language=en", ""),
        ("language=ja", "日本語"),
        ("language=Español", "Español"),
    ] {
        std::fs::write(&path, saved.replace("language=日本語", line)).unwrap();
        let loaded = read_slot_state(d.path());
        assert_eq!(loaded.language, expected);
        assert_eq!(loaded.nickname, "Test");
    }
}
