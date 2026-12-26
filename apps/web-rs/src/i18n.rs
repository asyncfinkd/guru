//! Russian localization backed by the existing i18next dictionary.

use std::sync::{Arc, OnceLock};

use i18next::{Hooks, I18next};
use serde_json::{Map, Value, json};

static TRANSLATIONS: OnceLock<I18next> = OnceLock::new();
const LOCALE: &str = include_str!("../../../packages/content/locales/ru.json");

#[derive(Clone, Copy, Default)]
pub struct Options<'a> {
    pub count: Option<f64>,
    pub args: &'a [(&'a str, &'a str)],
    pub default_value: Option<&'a Value>,
}

fn dictionary() -> &'static I18next {
    TRANSLATIONS.get_or_init(|| {
        let russian: Value = serde_json::from_str(LOCALE).expect("valid Russian dictionary");
        I18next::with_hooks(
            json!({
                "lng": "ru",
                "fallbackLng": "ru",
                "resources": { "ru": { "translation": russian } },
                "returnEmptyString": true,
                "interpolation": { "escapeValue": false }
            }),
            Hooks {
                returned_object_handler: Some(Arc::new(|key, _, _| {
                    Value::String(format!(
                        "key '{key} (ru)' returned an object instead of string."
                    ))
                })),
                ..Default::default()
            },
        )
    })
}

fn translate_inner(key: &str, options: Options<'_>, return_objects: bool) -> Value {
    let mut args: Map<String, Value> = options
        .args
        .iter()
        .map(|(name, value)| ((*name).into(), Value::String((*value).into())))
        .collect();
    if let Some(default_value) = options.default_value {
        args.insert("defaultValue".into(), default_value.clone());
    }
    args.insert("returnObjects".into(), Value::Bool(return_objects));
    let alternate = options
        .count
        .filter(|count| !count.is_finite())
        .map(|count| {
            // JSON has no non-finite numbers. Intl.PluralRules chooses "other" for
            // these counts; resolve that key with the original interpolation text.
            let text = if count == f64::INFINITY {
                "Infinity"
            } else if count == f64::NEG_INFINITY {
                "-Infinity"
            } else {
                "NaN"
            };
            args.insert("count".into(), Value::String(text.into()));
            format!("{key}_other")
        });
    if let Some(count) = options.count.filter(|count| count.is_finite()) {
        args.insert("count".into(), json!(count));
    }
    let keys = [alternate.as_deref().unwrap_or(key), key];
    let keys = if alternate.is_some() {
        &keys[..]
    } else {
        &keys[..1]
    };
    dictionary()
        .translate(keys, &Value::Object(args))
        .unwrap_or_else(|_| Value::String(key.into()))
}

/// The ordinary translation call, with i18next-style missing-key fallback.
pub fn t(key: &str) -> String {
    translate(key, Options::default())
}

/// The translation of a key with its interpolated values.
pub fn ta(key: &str, args: &[(&str, &str)]) -> String {
    let options = Options {
        args,
        ..Default::default()
    };
    translate(key, options)
}

/// Whether the dictionary has the key (i18next `exists`).
pub fn exists(key: &str) -> bool {
    dictionary().exists(key, &json!({}))
}

/// Translate a key with interpolation, Russian count forms and optional fallback.
pub fn translate(key: &str, options: Options<'_>) -> String {
    match translate_inner(key, options, false) {
        Value::String(text) => text,
        Value::Null => String::new(),
        value => value.to_string(),
    }
}

/// Translate an object or array using the library's `returnObjects` option.
pub fn translate_value(key: &str, options: Options<'_>) -> Value {
    translate_inner(key, options, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_russian_ui_copy_and_missing_key() {
        assert_eq!(t("auth.login"), "Войти");
        assert_eq!(t("auth.registerTitle"), "Регистрация");
        assert_eq!(t("translation:auth.login"), "Войти");
        assert_eq!(
            t("analytics.siteAudit.footer.items.legal:cookie_policy"),
            "cookie_policy"
        );
        assert_eq!(
            t("startingPoint.catalog.positions"),
            "startingPoint.catalog.positions"
        );
        assert_eq!(
            t("startingPoint.catalog.positions_one"),
            "{{count}} позиция"
        );
        assert_eq!(
            t("auth"),
            "key 'auth (ru)' returned an object instead of string."
        );
    }

    #[test]
    fn russian_cardinal_forms_match_i18next() {
        for (count, expected) in [
            (0.0, "0 позиций"),
            (1.0, "1 позиция"),
            (2.0, "2 позиции"),
            (5.0, "5 позиций"),
            (11.0, "11 позиций"),
            (14.0, "14 позиций"),
            (21.0, "21 позиция"),
            (22.0, "22 позиции"),
            (-21.0, "-21 позиция"),
            (1.5, "1.5 позиции"),
            (1.0001, "1.0001 позиция"),
            (1.9999, "1.9999 позиции"),
            (f64::INFINITY, "Infinity позиции"),
            (f64::NAN, "NaN позиции"),
        ] {
            assert_eq!(
                translate(
                    "startingPoint.catalog.positions",
                    Options {
                        count: Some(count),
                        ..Default::default()
                    }
                ),
                expected
            );
        }
        assert_eq!(
            translate(
                "analytics.productDemand.phrases",
                Options {
                    count: Some(22.0),
                    ..Default::default()
                }
            ),
            "22 фразы"
        );
    }

    #[test]
    fn interpolation_nesting_defaults_and_objects_match_i18next() {
        let fallback = Value::String("{{name}}".into());
        assert_eq!(
            translate(
                "does.not.exist",
                Options {
                    args: &[("name", "<Тест>&")],
                    default_value: Some(&fallback),
                    ..Default::default()
                }
            ),
            "<Тест>&"
        );
        for literal in ["$t(auth.login)", "{{other}}"] {
            assert_eq!(
                translate(
                    "does.not.exist",
                    Options {
                        args: &[("name", literal), ("other", "unexpected")],
                        default_value: Some(&fallback),
                        ..Default::default()
                    }
                ),
                literal
            );
        }
        assert_eq!(
            t("implementation.paidTools.rsya.launch.issues.search"),
            "Укажите свою оценку цены заявки для РСЯ или заполните прогноз групп Поиска"
        );
        let auth = translate_value("auth", Options::default());
        assert_eq!(auth.get("login"), Some(&Value::String("Войти".into())));
        let empty = Value::Array(Vec::new());
        assert_eq!(
            translate_value(
                "does.not.exist",
                Options {
                    default_value: Some(&empty),
                    ..Default::default()
                }
            ),
            empty
        );
        let array = "analytics.siteAudit.generic.contacts.checklists.contacts_communication";
        assert!(translate_value(array, Options::default()).is_array());
        assert_eq!(
            t(&format!("{array}.0")),
            translate_value(array, Options::default())[0]
                .as_str()
                .unwrap()
        );
    }
}
