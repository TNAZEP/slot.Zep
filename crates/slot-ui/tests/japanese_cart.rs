use slot_store::scan;
use slot_ui::{cart_face, clean_label, label_text};

#[test]
fn japanese_rom_names_use_printed_labels_even_in_english() {
    assert_eq!(clean_label("カ\u{3099}ラス"), "ガラス");
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(d.path().join("Games/GBA")).unwrap();
    std::fs::write(
        d.path().join("Games/GBA/ポケットモンスター 赤 (Japan).gba"),
        [0u8; 256],
    )
    .unwrap();
    let cart = &scan(d.path()).unwrap()[0];
    assert_eq!(label_text(cart), "ポケットモンスター 赤");
    assert!(!slot_ui::writes_by_hand(cart));
    let english = cart_face(cart);
    let title = slot_ui::title_line_face(&label_text(cart));
    assert!(title.rgba.chunks_exact(4).any(|p| p[3] != 0));
    let (_, strings) = slot_ui::lang::parse(include_str!("../../../languages/Japanese.xml")).unwrap();
    assert!(slot_ui::lang::install(strings));
    assert_eq!(cart_face(cart).rgba, english.rgba);
    assert_eq!(slot_ui::title_line_face(&label_text(cart)).rgba, title.rgba);
}
