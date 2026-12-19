# Adding a language

The handheld saves a language code in `Config/slot.state`. Missing or unknown codes select English. Open **General → Language** and press left or right to change the language. Gamebit stores its own preference in the browser.

## Handheld

1. Add the language to `crates/slot-store/src/language.rs`, including its picker order, stable code and native name.
2. Copy `ja.json` to a file named for the new code. Translate the values and preserve the named placeholders such as `{name}` and `{n}`. Keep the English keys unchanged. A missing key falls back to English.
3. Register the catalogue in `messages` in `crates/slot-ui/src/i18n.rs`. Follow the Japanese example to embed the file and parse it once.
4. Check the new script in `crates/slot-ui/src/text.rs`. Font selection is independent of the UI language. Include a suitable font and its license if the existing fonts lack coverage. Check cartridge labels, long titles, prompts and footer hints on the narrowest screen.
5. Extend the catalogue tests in `i18n.rs` and run `cargo test -p slot-ui --lib i18n` and `cargo test -p slot --test quick_menu`.

For new interface text, call `tr` on the English message before substituting user content. Use `tr_key` with an English fallback when a word has multiple meanings. Keep ROM names, file paths, network names and configuration keys intact. A worker rendering translated text needs the caller's language set on its thread.

The bundled M PLUS 1p Medium comes from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/mplus1p). Its license ships in `licenses/MPLUS1p-Medium.ttf.OFL.txt`.

## Gamebit

Copy `web/src/i18n/en` to a directory named for the code and translate its messages. Register the messages and native name in `web/src/i18n/index.ts`. Both language pickers use that list. Add the locale to `messages.spec.ts` and run the web tests and production build.
