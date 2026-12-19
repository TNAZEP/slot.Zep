//! English UI strings serve as message keys. Only translate interface copy,
//! never file names, SSIDs, collection names, or other user content.
use slot_store::Language;
use std::{cell::Cell, collections::HashMap, sync::OnceLock};

thread_local! {
    static CURRENT: Cell<Language> = const { Cell::new(Language::English) };
}

/// Each renderer (including the background face builder) owns its locale.
pub fn set_language(language: Language) {
    CURRENT.set(language);
}

pub fn language() -> Language {
    CURRENT.get()
}

type Messages = HashMap<&'static str, &'static str>;

fn messages(language: Language) -> Option<&'static Messages> {
    match language {
        Language::English => None,
        Language::Japanese => {
            static JA: OnceLock<Messages> = OnceLock::new();
            Some(JA.get_or_init(|| {
                serde_json::from_str(include_str!("../locales/ja.json"))
                    .expect("invalid Japanese catalogue")
            }))
        }
    }
}

pub fn tr(english: &str) -> &str {
    tr_key(english, english)
}

/// Use a distinct key when the same English word has several meanings.
pub fn tr_key<'a>(key: &str, fallback: &'a str) -> &'a str {
    messages(language())
        .and_then(|m| m.get(key).copied())
        .unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{text, QuickRow, QuickValue};

    #[test]
    fn catalogue_and_font_cover_the_japanese_menu() {
        set_language(Language::Japanese);
        assert_eq!(tr("System"), "システム");
        assert_eq!(tr("Missing message"), "Missing message");
        assert_eq!(QuickValue::Language.text(), "日本語");
        let font = text::label_font().unwrap();
        let ja = messages(Language::Japanese).unwrap();
        for row in QuickRow::ALL {
            let label = row.label();
            assert!(
                ja.contains_key(label)
                    || matches!(
                        label,
                        "Wi-Fi"
                            | "Game Boy"
                            | "Game Boy Color"
                            | "Game Boy Advance"
                            | "Gamebit"
                            | "RomM"
                            | "Start"
                    ),
                "{label}"
            );
        }
        for (key, value) in ja {
            assert!(!value.is_empty(), "{key}");
            for ch in value.chars() {
                assert!(text::glyph_font(font, ch).has_glyph(ch), "{key}: {ch}");
            }
            for part in key.split('{').skip(1) {
                let name = part.split('}').next().unwrap();
                assert!(value.contains(&format!("{{{name}}}")), "{key}");
            }
        }
    }

    #[test]
    fn mixed_titles_wrap_and_render_identically_in_both_languages() {
        let font = text::label_font().unwrap();
        let title = "星のカービィ夢の泉DX";
        let mut images = Vec::new();
        for language in Language::ALL {
            set_language(language);
            for ch in title.chars() {
                assert!(text::glyph_font(font, ch).has_glyph(ch));
            }
            let layout = text::fit(font, title, 150.0, 2, 24.0, 14.0);
            assert_eq!(layout.lines.len(), 2);
            assert_eq!(layout.lines.concat(), title);
            let pixels = text::coverage(150, 80, &layout);
            assert!(pixels.iter().any(|&a| a > 0));
            images.push(pixels);
        }
        assert_eq!(images[0], images[1]);
    }
}
