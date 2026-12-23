# Adding a language

## Handheld

1. Copy `languages/English.xml` and set the language name to its native spelling. Use `languages/Japanese.xml` as an example.
2. Translate the text inside each string element. Keep the English keys and placeholders such as `{name}` intact. Missing translations fall back to English.
3. Put your XML file in `Languages/` on the card to test it. For bundled languages, commit it under `languages/`. The build copies these files into `System/languages/`. A file in `Languages/` takes priority over a bundled file with the same language name.
4. Choose **Settings → System → Language** and press A to restart. The name is stored in `Config/slot.state`. Older slot.Zep settings using `ja` or `en` migrate automatically.
5. Check long names, help text and missing glyphs. Run `cargo test -p slot-ui --lib --test lang_template --test japanese --test japanese_cart`. To refresh the English template after changing user-facing strings, run `SLOT_WRITE_LANGUAGE_TEMPLATE=1 cargo test -p slot-ui --test lang_template the_english_template_holds_every_string` and update the translations.

Use `slot_ui::lang::t` or `tf` for interface text. Never translate user content such as a ROM name. Font selection in `crates/slot-ui/src/text.rs` works independently of the chosen language.

The bundled M PLUS 1p Medium comes from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/mplus1p). Its license ships in `licenses/MPLUS1p-Medium.ttf.OFL.txt`.

## Gamebit

Copy `web/src/i18n/en` to a directory named for the code and translate its messages. Register the messages and native name in `web/src/i18n/index.ts`. Both language pickers use that list. Add the locale to `messages.spec.ts` and run the web tests and production build.
