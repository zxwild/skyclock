# Localizing SkyClock

SkyClock uses [Project Fluent](https://projectfluent.org/). Each language has one UTF-8 `.ftl` file in [locales](../locales). Use [en.ftl](../locales/en.ftl) as the reference for message IDs, variables and English wording.

## Choosing a language

**English is the default.** Players can change the interface under **Settings → General → Language**. SkyClock saves the choice globally and also records it in the active profile, if there is one.

| Language | File | Name in the menu |
| --- | --- | --- |
| English | [en.ftl](../locales/en.ftl) | English |
| Russian | [ru.ftl](../locales/ru.ftl) | Русский |
| Spanish | [es.ftl](../locales/es.ftl) | Español |
| German | [de.ftl](../locales/de.ftl) | Deutsch |
| French | [fr.ftl](../locales/fr.ftl) | Français |
| Simplified Chinese | [zh-CN.ftl](../locales/zh-CN.ftl) | 简体中文 |
| Japanese | [ja.ftl](../locales/ja.ftl) | 日本語 |

On a fresh installation, `default_language` in [the configuration](../config/default_config.toml) sets the initial language. With an existing save, a player's `preferred_language` takes priority over `global_language`. An omitted configuration or global language field defaults to `en`.

[LocalizationManager](../crates/clock-core/src/i18n.rs) tries the exact language code, then a case-insensitive match, then the primary language. For example, `de-AT` resolves to `de`. If a saved language is unavailable, SkyClock displays English and keeps the saved preference. A missing message falls back to English, then to the message ID.

## Adding a translation

1. Copy `locales/en.ftl` to a file named with a BCP 47 language tag, such as `it.ftl` or `pt-BR.ftl`.
2. Translate the values. Keep the message IDs and variables such as `$time`, `$period`, `$stage` and `$count` intact. Use the language's own name for `language-name`.
3. Restart SkyClock and choose the language in Settings. Adding an external file requires no rebuild.

An Italian translation could start with these entries.

```fluent
language-name = Italiano
app-title = Orologio del Sole
question-what-time = Che ore sono?
button-answer = Rispondi
profile-name-suggestions = Alice, Luca, Sofia, Marco, Luna, Leo
period-night = Notte e mattina
period-day = Giorno e sera
time-format-12h = { $time } ({ $period })
```

- **Time of day.** Use words children know for both halves of the 12-hour clock. Avoid AM and PM in the buttons. With the default settings, `period-night` covers midnight through 11:59 and `period-day` covers noon through 23:59. The four `phase-*` messages describe the scenery separately.
- **Short labels.** Keep `roller-hours-short`, `roller-minutes-short` and `roller-seconds-short` short enough for three wheels side by side on a narrow panel.
- **Names.** Supply six short suggestions for the profile editor, separated by ASCII commas.
- **Plurals.** Fluent chooses a CLDR category for the language and number. Translate `unit-hours`, `unit-minutes`, `unit-seconds`, `stats-correct-count`, `stats-wrong-count` and `stats-streak-count`. Mark one default variant with `*`. Languages such as Russian also use `few` and `many`.

```fluent
stats-correct-count = { $count ->
    [one] { $count } risposta corretta
   *[other] { $count } risposte corrette
}
```

## Packaging and testing

SkyClock looks for `locales/` in the working directory, then beside the executable and up to three parent directories above it. A valid external directory supplies the entire language list. Keep an up-to-date `en.ftl` and every language you want to offer there. If the directory is absent or fails to load, the game uses its embedded translations.

To ship a new language inside the executable, add an entry such as `("it", include_str!("../../../locales/it.ftl"))` to `load_localization` in [clock-app](../crates/clock-app/src/main.rs) and rebuild.

Run the localization and profile tests from the workspace root.

```sh
cargo test --locked -p clock-core --test core_tests
```

The `all_bundled_locales_have_complete_key_parity` test loads each file in isolation so that English fallback cannot conceal missing required labels. When adding a message, update the test in [core_tests.rs](../crates/clock-core/tests/core_tests.rs) and all language files.

In the game, check the window title, profile suggestions and feedback. Try the narrowest answer panel (20%) at 800×600 with seconds visible. Check noon and midnight in 12-hour mode, then restart to confirm the saved language.
