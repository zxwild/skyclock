# Локализация и добавление новых языков

Локализация построена на базе **Project Fluent** (`fluent-bundle` + `unic-langid`). Все тексты вынесены в отдельные `.ftl`-файлы в каталоге `locales/`.

Добавление нового языка **не требует изменения игровой логики или перекомпиляции** (при запуске рядом с каталогом `locales/` файл обнаруживается автоматически).

## Встроенные языки

| Код (BCP 47) | Файл | Язык |
| --- | --- | --- |
| `en` | `locales/en.ftl` | English *(по умолчанию)* |
| `ru` | `locales/ru.ftl` | Русский *(полные склонения one/few/many)* |
| `es` | `locales/es.ftl` | Español |
| `de` | `locales/de.ftl` | Deutsch |
| `fr` | `locales/fr.ftl` | Français |
| `zh-CN` | `locales/zh-CN.ftl` | 简体中文 |
| `ja` | `locales/ja.ftl` | 日本語 |

---

## Как добавить новый язык

1. Скопируйте эталонный файл `locales/en.ftl` в `locales/<lang-code>.ftl`, используя валидный BCP 47 идентификатор (например, `locales/it.ftl`, `locales/pt-BR.ftl`, `locales/kk.ftl`, `locales/uk.ftl`).
2. Переведите значения всех ключей, начиная с `language-name` (это название отобразится в меню выбора языка):
   ```fluent
   language-name = Italiano

   app-title = Orologio del Sole
   question-what-time = Che ore sono?
   button-answer = Rispondi
   ```
3. **Обязательное правило для 12-часового формата:**
   Ключи `period-day` и `period-night` **всегда** переводятся как «День» и «Ночь» на целевом языке — **никогда не используйте обозначения `AM` / `PM`**.
   ```fluent
   period-day = Giorno
   period-night = Notte
   time-format-12h = { $time } ({ $period })
   ```
4. **Склонения и множественное число:**
   Fluent автоматически применяет правила CLDR для выбранного кода языка. Используйте селекторы `[one]`, `[few]`, `[many]`, `*[other]` для ключей `unit-hours`, `unit-minutes`, `unit-seconds`, `stats-correct-count`, `stats-wrong-count`, `stats-streak-count`:
   ```fluent
   # Пример для русского языка (3 формы склонения)
   stats-correct-count = { $count ->
       [one] { $count } правильный ответ
       [few] { $count } правильных ответа
      *[many] { $count } правильных ответов
   }
   ```
5. **Откат (fallback):** если какой-либо ключ временно отсутствует в новом файле, `LocalizationManager` автоматически подставит перевод из английского языка (`en.ftl`).

## Проверка полноты и валидности переводов

Запустите автотесты ядра — тест `all_bundled_locales_have_complete_key_parity` автоматически загрузит все `.ftl`-файлы из `locales/`, проверит синтаксис Fluent, наличие всех обязательных ключей, корректность подстановки параметров, склонения и отсутствие `AM`/`PM`:

```bash
cargo test -p clock-core localization all_bundled_locales_have_complete_key_parity
```

Если вы хотите, чтобы новый язык также был встроен внутрь портативного бинарника (на случай запуска без внешнего каталога `locales/`), добавьте его строку `include_str!` в `load_localization` в `crates/clock-app/src/main.rs`.
