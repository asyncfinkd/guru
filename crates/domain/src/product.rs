//! Gate 0 «Продукт, сегмент и задача клиента · Продукт/Услуга» (docs/domain/01-gates-0-2.md).

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const JTBD_PART_MAX_CHARS: usize = 1000;
/// «Лимит: 4 JTBD».
pub const MAX_JTBD: usize = 4;

pub fn can_add_jtbd(current: usize) -> bool {
    current < MAX_JTBD
}

/// One JTBD: «Когда …, клиент хочет …, чтобы …».
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Jtbd {
    /// «В какой ситуации».
    pub situation: Option<String>,
    /// «Какой клиент хочет».
    pub desired_action: Option<String>,
    /// «Получить результат».
    pub result: Option<String>,
}

fn filled(v: Option<&str>) -> bool {
    v.is_some_and(|s| !s.trim().is_empty())
}

impl Jtbd {
    fn parts(&self) -> [Option<&str>; 3] {
        [
            self.situation.as_deref(),
            self.desired_action.as_deref(),
            self.result.as_deref(),
        ]
    }

    pub fn is_complete(&self) -> bool {
        self.parts().into_iter().all(filled)
    }

    pub fn is_touched(&self) -> bool {
        self.parts().into_iter().any(filled)
    }

    /// «Единая формулировка JTBD». With `placeholders`, missing parts read «…» and the full template is kept.
    pub fn sentence(&self, placeholders: bool) -> String {
        let part = |v: Option<&str>| {
            let v = v.map(str::trim).unwrap_or("");
            if v.is_empty() && placeholders {
                "…".to_owned()
            } else {
                v.to_owned()
            }
        };
        let [s, d, r] = self.parts().map(part);
        if placeholders || (!s.is_empty() && !d.is_empty() && !r.is_empty()) {
            return format!("Когда {s}, клиент хочет {d}, чтобы {r}.");
        }
        if s.is_empty() && d.is_empty() && r.is_empty() {
            return String::new();
        }
        let pieces: Vec<String> = [
            (!s.is_empty()).then(|| format!("Когда {s}")),
            (!d.is_empty()).then(|| format!("клиент хочет {d}")),
            (!r.is_empty()).then(|| format!("чтобы {r}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        format!("{}.", pieces.join(", "))
    }
}

/// Trim each part; empty → not set. Returns the failing field name.
pub fn validate_jtbd(j: Jtbd) -> Result<Jtbd, (&'static str, TextError)> {
    let f = |name: &'static str, v: Option<String>| {
        text::optional_text(v.as_deref(), JTBD_PART_MAX_CHARS).map_err(|e| (name, e))
    };
    Ok(Jtbd {
        situation: f("situation", j.situation)?,
        desired_action: f("desired_action", j.desired_action)?,
        result: f("result", j.result)?,
    })
}

/// A part of the product block that is filled elsewhere (later slices) or resolved from the company.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Part {
    pub complete: bool,
    pub touched: bool,
}

impl Part {
    /// A single-wording part («Единая формулировка»): complete and touched when any resolved value is filled.
    pub fn from_values<'a>(values: impl IntoIterator<Item = Option<&'a str>>) -> Part {
        let any = values.into_iter().any(filled);
        Part {
            complete: any,
            touched: any,
        }
    }
}

/// What the status of one product is computed from. Segments and positioning are resolved: the product's own
/// records, else the company's (segments: the company segments chosen for the product, all by default).
/// The USP, offers and the keyword foundation never inherit from the company.
#[derive(Debug, Clone, Default)]
pub struct ProductFacts<'a> {
    pub jtbd: &'a [Jtbd],
    pub segments: Part,
    pub positioning: Part,
    pub usp: Part,
    pub offers: Part,
    pub keywords: Part,
    pub description: Part,
}

/// Every part complete → «Готово»; anything filled → «В работе»; else «Не начато».
/// JTBD is complete when there is at least one and each has all three parts.
pub fn status(f: &ProductFacts<'_>) -> BlockStatus {
    let jtbd = Part {
        complete: !f.jtbd.is_empty() && f.jtbd.iter().all(Jtbd::is_complete),
        touched: f.jtbd.iter().any(Jtbd::is_touched),
    };
    let parts = [
        jtbd,
        f.segments,
        f.positioning,
        f.usp,
        f.offers,
        f.keywords,
        f.description,
    ];
    if parts.iter().all(|p| p.complete) {
        BlockStatus::Ready
    } else if parts.iter().any(|p| p.touched) {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotStarted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jtbd(s: &str, d: &str, r: &str) -> Jtbd {
        let o = |v: &str| (!v.is_empty()).then(|| v.to_owned());
        Jtbd {
            situation: o(s),
            desired_action: o(d),
            result: o(r),
        }
    }

    /// «Продукт, сегмент и задача клиента»: JTBD sentence.
    #[test]
    fn product_jtbd_sentence() {
        let full = jtbd(
            "нужен подарок",
            "найти небанальный подарок",
            "подарок порадовал",
        );
        assert_eq!(
            full.sentence(false),
            "Когда нужен подарок, клиент хочет найти небанальный подарок, чтобы подарок порадовал."
        );
        let half = jtbd("нужен подарок", "", "подарок порадовал");
        assert_eq!(
            half.sentence(false),
            "Когда нужен подарок, чтобы подарок порадовал."
        );
        assert_eq!(
            half.sentence(true),
            "Когда нужен подарок, клиент хочет …, чтобы подарок порадовал."
        );
        assert_eq!(Jtbd::default().sentence(false), "");
        assert_eq!(
            Jtbd::default().sentence(true),
            "Когда …, клиент хочет …, чтобы …."
        );
    }

    /// «Продукт, сегмент и задача клиента»: status.
    #[test]
    fn product_status() {
        assert_eq!(status(&ProductFacts::default()), BlockStatus::NotStarted);
        let one = [jtbd("a", "", "")];
        assert_eq!(
            status(&ProductFacts {
                jtbd: &one,
                ..Default::default()
            }),
            BlockStatus::InProgress
        );
        // Company values alone (inherited positioning) already count as started.
        let inherited = ProductFacts {
            positioning: Part::from_values([Some("позиция")]),
            ..Default::default()
        };
        assert_eq!(status(&inherited), BlockStatus::InProgress);
        let done = Part {
            complete: true,
            touched: true,
        };
        let full = [jtbd("a", "b", "c")];
        let ready = ProductFacts {
            jtbd: &full,
            segments: done,
            positioning: done,
            usp: done,
            offers: done,
            keywords: done,
            description: done,
        };
        assert_eq!(status(&ready), BlockStatus::Ready);
        let partial = [jtbd("a", "b", "c"), jtbd("a", "", "c")];
        assert_eq!(
            status(&ProductFacts {
                jtbd: &partial,
                ..ready
            }),
            BlockStatus::InProgress
        );
        assert_eq!(
            status(&ProductFacts { jtbd: &[], ..ready }),
            BlockStatus::InProgress
        );
    }

    /// «Продукт, сегмент и задача клиента»: JTBD limits and text rules.
    #[test]
    fn product_jtbd_rules() {
        assert!(can_add_jtbd(3));
        assert!(!can_add_jtbd(4));
        let v = validate_jtbd(jtbd("  утром ", " ", "")).unwrap();
        assert_eq!(v, jtbd("утром", "", ""));
        let e = validate_jtbd(Jtbd {
            result: Some("я".repeat(1001)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "result");
    }
}
