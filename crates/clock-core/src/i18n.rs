use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

use crate::answer::TimeFormat;
use crate::config::DayPeriodConfig;
use crate::error::{CoreError, CoreResult};
use crate::time::{DayPeriod, GameTime, TimeOfDayPhase};

/// Descriptor of an available locale discovered from `.ftl` localization resources.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableLocale {
    pub code: String,
    pub display_name: String,
}

/// Thread-safe Fluent localization manager supporting pluralization, declensions,
/// dynamic language discovery from external `.ftl` files, and fallback to the default locale.
pub struct LocalizationManager {
    bundles: BTreeMap<String, FluentBundle<FluentResource>>,
    available: Vec<AvailableLocale>,
    default_locale: String,
    active_locale: String,
}

impl LocalizationManager {
    /// Discovers and loads all `*.ftl` files from `dir`.
    /// Adding a new language only requires dropping a `<lang>.ftl` file into `dir`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_dir(dir: impl AsRef<Path>, default_locale: &str) -> CoreResult<Self> {
        let dir = dir.as_ref();
        let read_dir = fs::read_dir(dir).map_err(|source| CoreError::IoRead {
            path: dir.to_path_buf(),
            source,
        })?;

        let mut raw_entries: Vec<(String, String)> = Vec::new();
        for entry_res in read_dir {
            let entry = entry_res.map_err(|source| CoreError::IoRead {
                path: dir.to_path_buf(),
                source,
            })?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("ftl") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let content = fs::read_to_string(&path).map_err(|source| CoreError::IoRead {
                path: path.clone(),
                source,
            })?;
            raw_entries.push((stem.to_string(), content));
        }

        raw_entries.sort_by(|a, b| a.0.cmp(&b.0));
        let borrowed: Vec<(&str, &str)> = raw_entries
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        Self::from_entries(&borrowed, default_locale)
    }

    /// Builds a [`LocalizationManager`] from `(locale_code, ftl_source)` pairs.
    pub fn from_entries(entries: &[(&str, &str)], default_locale: &str) -> CoreResult<Self> {
        let mut bundles = BTreeMap::new();
        let mut available = Vec::new();

        for &(code, source) in entries {
            let lang_id: LanguageIdentifier = code
                .parse()
                .map_err(|_| CoreError::InvalidLanguageId(code.to_string()))?;

            let resource = FluentResource::try_new(source.to_string()).map_err(|(_, errs)| {
                let details = errs
                    .iter()
                    .map(|e| format!("{e:?}"))
                    .collect::<Vec<_>>()
                    .join("; ");
                CoreError::LocalizationParse {
                    locale: code.to_string(),
                    details,
                }
            })?;

            let mut bundle = FluentBundle::new_concurrent(vec![lang_id]);
            // Disable Unicode bidi isolation marks so UI font renderers never show tofu glyphs.
            bundle.set_use_isolating(false);
            bundle.add_resource(resource).map_err(|errs| {
                let details = errs
                    .iter()
                    .map(|e| format!("{e:?}"))
                    .collect::<Vec<_>>()
                    .join("; ");
                CoreError::LocalizationParse {
                    locale: code.to_string(),
                    details,
                }
            })?;

            let display_name = format_from_bundle(&bundle, "language-name", None)
                .unwrap_or_else(|| code.to_string());

            available.push(AvailableLocale {
                code: code.to_string(),
                display_name,
            });
            bundles.insert(code.to_string(), bundle);
        }

        let resolved_default = resolve_locale_key(&bundles, default_locale)
            .ok_or_else(|| CoreError::LocaleNotFound(default_locale.to_string()))?;

        Ok(Self {
            bundles,
            available,
            default_locale: resolved_default.clone(),
            active_locale: resolved_default,
        })
    }

    pub fn available_locales(&self) -> &[AvailableLocale] {
        &self.available
    }

    pub fn active_locale(&self) -> &str {
        &self.active_locale
    }

    pub fn default_locale(&self) -> &str {
        &self.default_locale
    }

    /// Switches the active language, supporting exact matches and language-prefix matches
    /// (e.g. `"ru-RU"` resolves to `"ru"`).
    pub fn set_locale(&mut self, locale: &str) -> CoreResult<()> {
        let resolved = resolve_locale_key(&self.bundles, locale)
            .ok_or_else(|| CoreError::LocaleNotFound(locale.to_string()))?;
        self.active_locale = resolved;
        Ok(())
    }

    /// Restore a preference without carrying the previous player's language
    /// across profiles when a translation pack is no longer installed.
    pub fn set_locale_or_default(&mut self, locale: &str) {
        if self.set_locale(locale).is_err() {
            self.active_locale.clone_from(&self.default_locale);
        }
    }

    /// Translates a message key without arguments, falling back to the default locale and finally
    /// returning the key itself if missing everywhere.
    pub fn tr(&self, key: &str) -> String {
        self.tr_optional(key, None)
            .unwrap_or_else(|| key.to_string())
    }

    /// Translates a message key with Fluent arguments (numbers for plurals, names, cases, etc.).
    pub fn tr_args(&self, key: &str, args: &FluentArgs<'_>) -> String {
        self.tr_optional(key, Some(args))
            .unwrap_or_else(|| key.to_string())
    }

    /// Convenience helper for formatting a message with a single string parameter.
    pub fn tr_param(&self, key: &str, param_name: &str, value: &str) -> String {
        let mut args = FluentArgs::new();
        args.set(param_name, FluentValue::from(value));
        self.tr_args(key, &args)
    }

    fn tr_optional(&self, key: &str, args: Option<&FluentArgs<'_>>) -> Option<String> {
        if let Some(active_bundle) = self.bundles.get(&self.active_locale)
            && let Some(text) = format_from_bundle(active_bundle, key, args)
        {
            return Some(text);
        }
        if self.active_locale != self.default_locale
            && let Some(default_bundle) = self.bundles.get(&self.default_locale)
            && let Some(text) = format_from_bundle(default_bundle, key, args)
        {
            return Some(text);
        }
        None
    }

    /// Localized label for Day / Night (never AM/PM).
    pub fn period_label(&self, period: DayPeriod) -> String {
        self.tr(period.i18n_key())
    }

    /// Localized label for Morning / Day / Evening / Night diurnal phase.
    pub fn phase_label(&self, phase: TimeOfDayPhase) -> String {
        self.tr(phase.i18n_key())
    }

    pub fn format_hours(&self, count: u64) -> String {
        self.tr_count("unit-hours", count)
    }

    pub fn format_minutes(&self, count: u64) -> String {
        self.tr_count("unit-minutes", count)
    }

    pub fn format_seconds(&self, count: u64) -> String {
        self.tr_count("unit-seconds", count)
    }

    pub fn format_correct_answers(&self, count: u64) -> String {
        self.tr_count("stats-correct-count", count)
    }

    pub fn format_wrong_answers(&self, count: u64) -> String {
        self.tr_count("stats-wrong-count", count)
    }

    pub fn format_streak(&self, count: u64) -> String {
        self.tr_count("stats-streak-count", count)
    }

    /// Formats a [`GameTime`] in a child-friendly localized form matching the active [`TimeFormat`].
    pub fn format_time_display(
        &self,
        time: GameTime,
        format: TimeFormat,
        show_seconds: bool,
        periods: &DayPeriodConfig,
    ) -> String {
        match format {
            TimeFormat::TwelveHour => {
                let t12 = time.to_12h(periods);
                let time_str = if show_seconds {
                    format!("{}:{:02}:{:02}", t12.hour, t12.minute, t12.second)
                } else {
                    format!("{}:{:02}", t12.hour, t12.minute)
                };
                let period_str = self.period_label(t12.period);
                let mut args = FluentArgs::new();
                args.set("time", FluentValue::from(time_str));
                args.set("period", FluentValue::from(period_str));
                self.tr_args("time-format-12h", &args)
            }
            TimeFormat::TwentyFourHour => {
                if show_seconds {
                    format!(
                        "{:02}:{:02}:{:02}",
                        time.hour(),
                        time.minute(),
                        time.second()
                    )
                } else {
                    format!("{:02}:{:02}", time.hour(), time.minute())
                }
            }
        }
    }

    fn tr_count(&self, key: &str, count: u64) -> String {
        let mut args = FluentArgs::new();
        args.set("count", FluentValue::from(count));
        self.tr_args(key, &args)
    }
}

fn format_from_bundle(
    bundle: &FluentBundle<FluentResource>,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let msg = bundle.get_message(key)?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let formatted = bundle.format_pattern(pattern, args, &mut errors);
    Some(formatted.into_owned())
}

fn resolve_locale_key(
    bundles: &BTreeMap<String, FluentBundle<FluentResource>>,
    requested: &str,
) -> Option<String> {
    let trimmed = requested.trim();
    if bundles.contains_key(trimmed) {
        return Some(trimmed.to_string());
    }
    let lower = trimmed.to_ascii_lowercase();
    if let Some(exact_ci) = bundles.keys().find(|k| k.to_ascii_lowercase() == lower) {
        return Some(exact_ci.clone());
    }
    // Fall back to primary language subtag (e.g. "ru-RU" -> "ru", "zh-Hans-CN" -> "zh-CN" or "zh").
    let primary = lower.split(['-', '_']).next().unwrap_or("");
    if !primary.is_empty()
        && let Some(prefix_match) = bundles.keys().find(|k| {
            let kl = k.to_ascii_lowercase();
            kl == primary || kl.starts_with(&format!("{primary}-"))
        })
    {
        return Some(prefix_match.clone());
    }
    None
}
