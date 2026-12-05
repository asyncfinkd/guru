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

/// «Сегменты компании» chosen for a product. `None` = «Все сегменты» (the default).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SelectionError {
    #[error("no segment chosen")]
    Empty,
    #[error("unknown segment")]
    Unknown,
}

/// Normalise a checkbox choice against the active company segments: at least one must stay checked; every
/// active segment checked → «Все сегменты» (`None`). Duplicates are dropped, order follows `active`.
pub fn normalize_selection<T: PartialEq + Copy>(
    active: &[T],
    chosen: &[T],
) -> Result<Option<Vec<T>>, SelectionError> {
    if chosen.is_empty() {
        return Err(SelectionError::Empty);
    }
    if chosen.iter().any(|id| !active.contains(id)) {
        return Err(SelectionError::Unknown);
    }
    let picked: Vec<T> = active
        .iter()
        .copied()
        .filter(|id| chosen.contains(id))
        .collect();
    Ok((picked.len() < active.len()).then_some(picked))
}

/// The company segments a product uses: all active ones, or the chosen ones that are still active
/// (an archived choice simply drops out; nothing left → none, «Выберите сегменты компании для продукта.»).
pub fn resolve_segments<T: PartialEq + Copy>(active: &[T], selection: Option<&[T]>) -> Vec<T> {
    match selection {
        None => active.to_vec(),
        Some(ids) => active
            .iter()
            .copied()
            .filter(|id| ids.contains(id))
            .collect(),
    }
}

/// «Позиционирование · Продукт/Услуга»: the product's own record, else the company's («Унаследовано: Весь проект»).
pub fn resolve_positioning<'a>(
    own: Option<&'a crate::positioning::Positioning>,
    company: &'a crate::positioning::Positioning,
) -> &'a crate::positioning::Positioning {
    own.unwrap_or(company)
}

impl Part {
    /// УТП (product's own, never inherited): complete when the unified wording is filled; touched when any field is.
    pub fn of_usp(u: Option<&crate::usp::Usp>) -> Part {
        u.map_or_else(Part::default, |u| Part {
            complete: filled(u.unified.as_deref()),
            touched: u.has_content(),
        })
    }

    /// Offers: complete when there is at least one and each has «Единый оффер» and «Основной CTA»
    /// (the three lenses only help compose it); touched when any field of any offer is filled.
    pub fn of_offers(offers: &[crate::offer::OfferFields]) -> Part {
        let fields = |o: &crate::offer::OfferFields| {
            [
                o.rational.clone(),
                o.irrational.clone(),
                o.social.clone(),
                o.unified.clone(),
                o.cta_primary.clone(),
                o.cta_secondary.clone(),
                o.cta_alternative.clone(),
            ]
        };
        Part {
            complete: !offers.is_empty()
                && offers
                    .iter()
                    .all(|o| filled(o.unified.as_deref()) && filled(o.cta_primary.as_deref())),
            touched: offers
                .iter()
                .any(|o| fields(o).iter().any(|v| filled(v.as_deref()))),
        }
    }

    /// Keyword foundation (never inherited): complete when the product has a confirmed phrase of its own;
    /// touched when it has any non-empty phrase.
    pub fn of_keywords(phrases: &[crate::keyword::ProductPhrase]) -> Part {
        let (total, confirmed) = crate::keyword::product_counts(phrases);
        Part {
            complete: confirmed > 0,
            touched: total > 0,
        }
    }

    /// Positioning: complete when the unified wording is filled; touched when any field is.
    pub fn of_positioning(p: &crate::positioning::Positioning) -> Part {
        Part {
            complete: filled(p.unified.as_deref()),
            touched: [&p.category, &p.key_difference, &p.basis, &p.unified]
                .into_iter()
                .any(|v| filled(v.as_deref())),
        }
    }
}

/// «Лимит: 3 оффера».
pub const MAX_OFFERS: usize = 3;

pub fn can_add_offer(current: usize) -> bool {
    current < MAX_OFFERS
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

    /// «Продукт, сегмент и задача клиента»: segments chosen for the product.
    #[test]
    fn product_segment_selection() {
        let active = [1, 2, 3];
        assert_eq!(
            normalize_selection(&active, &[]),
            Err(SelectionError::Empty)
        );
        assert_eq!(
            normalize_selection(&active, &[9]),
            Err(SelectionError::Unknown)
        );
        assert_eq!(
            normalize_selection(&active, &[3, 1, 3]),
            Ok(Some(vec![1, 3]))
        );
        assert_eq!(normalize_selection(&active, &[2, 1, 3]), Ok(None));
        assert_eq!(resolve_segments(&active, None), vec![1, 2, 3]);
        assert_eq!(resolve_segments(&[1, 2], Some(&[3][..])), Vec::<i32>::new());
        assert_eq!(resolve_segments(&active, Some(&[3, 1][..])), vec![1, 3]);
    }

    /// «Продукт, сегмент и задача клиента»: positioning inherits the company's.
    #[test]
    fn product_positioning_inherits() {
        use crate::positioning::Positioning;
        let company = Positioning {
            unified: Some("Мы №2".into()),
            ..Default::default()
        };
        assert_eq!(resolve_positioning(None, &company), &company);
        let own = Positioning {
            category: Some("кофе".into()),
            ..Default::default()
        };
        assert_eq!(resolve_positioning(Some(&own), &company), &own);
        assert_eq!(
            Part::of_positioning(&own),
            Part {
                complete: false,
                touched: true
            }
        );
        assert!(Part::of_positioning(&company).complete);
    }

    /// «Продукт, сегмент и задача клиента»: USP and offers.
    #[test]
    fn product_usp_and_offers() {
        use crate::offer::OfferFields;
        use crate::usp::Usp;
        assert_eq!(Part::of_usp(None), Part::default());
        let half = Usp {
            strength: Some("важно".into()),
            ..Default::default()
        };
        assert_eq!(
            Part::of_usp(Some(&half)),
            Part {
                complete: false,
                touched: true
            }
        );
        let done = Usp {
            unified: Some("Пицца за 30 минут".into()),
            ..Default::default()
        };
        assert!(Part::of_usp(Some(&done)).complete);

        assert!(can_add_offer(2));
        assert!(!can_add_offer(3));
        assert_eq!(Part::of_offers(&[]), Part::default());
        let lens_only = OfferFields {
            rational: Some("доставка".into()),
            ..Default::default()
        };
        let full = OfferFields {
            unified: Some("Гарантия".into()),
            cta_primary: Some("Купить".into()),
            ..Default::default()
        };
        assert_eq!(
            Part::of_offers(&[full.clone(), lens_only.clone()]),
            Part {
                complete: false,
                touched: true
            }
        );
        assert!(Part::of_offers(&[full]).complete);
        assert!(!Part::of_offers(&[OfferFields::default()]).touched);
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
