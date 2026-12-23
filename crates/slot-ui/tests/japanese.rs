#[test]
fn japanese_dates_edit_in_display_order() {
    use slot_ui::{ClockPicker, ClockRow, Part};
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(slot_ui::lang::BUILT_IN_DIR);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("Japanese.xml"),
        include_str!("../../../languages/Japanese.xml"),
    )
    .unwrap();
    assert!(slot_ui::lang::load(root.path(), "日本語"));
    let mut picker = ClockPicker::from_ymd(2026, 12, 19);
    assert_eq!(picker.value_text(ClockRow::Date), "2026年12月19日");
    assert_eq!(
        slot_ui::date_time_text(picker.secs(), true),
        "12月19日 00:00"
    );
    picker.a();
    for part in [Part::Year, Part::Month, Part::Day] {
        assert_eq!(picker.part(), Some(part));
        assert!(picker.faces().caret.is_some());
        picker.right();
    }
}
