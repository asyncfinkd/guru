//! Gate 0 product block → «Описание продукта/услуги» (docs/domain/01-gates-0-2.md).
//! One approved text per product; a draft is synthesised from the product analysis.

use crate::gate0::BlockStatus;
use crate::product::Part;

/// The draft and the approved text are at most this long.
pub const MAX_CHARS: usize = 2000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudienceSource {
    pub unified: String,
    pub need_response: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JtbdSource {
    pub sentence: String,
    pub result: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PositioningSource {
    pub unified: String,
    pub category: String,
    pub key_difference: String,
    pub basis: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UspSource {
    pub unified: String,
    pub client_gets: String,
    pub client_change: String,
    pub uniqueness: String,
    pub strength: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfferSource {
    pub unified: String,
    pub rational: String,
    pub irrational: String,
    pub social: String,
    pub cta: [String; 3],
}

/// The product analysis the description is built from. Callers pass only filled records: JTBD with a
/// sentence, positioning / USP / offers with a unified wording; audience = every chosen company segment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sources {
    /// The catalog description of the product.
    pub catalog: String,
    pub audience: Vec<AudienceSource>,
    pub jtbd: Vec<JtbdSource>,
    pub positioning: Vec<PositioningSource>,
    pub usp: Vec<UspSource>,
    pub offers: Vec<OfferSource>,
    /// Confirmed phrases of the product's own keyword foundation (not pinned to another product).
    pub keywords: Vec<String>,
}

impl Sources {
    /// «Из: Каталог · ЦА · JTBD · Позиционирование · УТП · Оффер и выгоды · Ключевые слова».
    pub fn names(&self) -> Vec<&'static str> {
        [
            (!self.catalog.trim().is_empty(), "Каталог"),
            (!self.audience.is_empty(), "ЦА"),
            (!self.jtbd.is_empty(), "JTBD"),
            (!self.positioning.is_empty(), "Позиционирование"),
            (!self.usp.is_empty(), "УТП"),
            (!self.offers.is_empty(), "Оффер и выгоды"),
            (!self.keywords.is_empty(), "Ключевые слова"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect()
    }

    /// FNV-1a over every source text: stored at approval to notice later source changes.
    pub fn signature(&self) -> String {
        let mut parts: Vec<&str> = vec![&self.catalog];
        for a in &self.audience {
            parts.extend(["a", &a.unified, &a.need_response]);
        }
        for j in &self.jtbd {
            parts.extend(["j", &j.sentence, &j.result]);
        }
        for p in &self.positioning {
            parts.extend(["p", &p.unified, &p.category, &p.key_difference, &p.basis]);
        }
        for u in &self.usp {
            parts.extend([
                "u",
                &u.unified,
                &u.client_gets,
                &u.client_change,
                &u.uniqueness,
                &u.strength,
            ]);
        }
        for o in &self.offers {
            parts.extend(["o", &o.unified, &o.rational, &o.irrational, &o.social]);
            parts.extend(o.cta.iter().map(String::as_str));
        }
        for k in &self.keywords {
            parts.extend(["k", k]);
        }
        let mut hash: u32 = 2_166_136_261;
        for part in parts {
            for byte in part.bytes().chain([0x1f]) {
                hash ^= u32::from(byte);
                hash = hash.wrapping_mul(16_777_619);
            }
        }
        format!("{hash:x}")
    }
}

fn lower(s: &str) -> String {
    s.to_lowercase()
}

/// The draft from the analysis: up to five sentences, duplicates (case and spaces ignored) dropped:
/// 1. the first offer, else the catalog description, else «{name} — {descriptor}», else the name;
/// 2. the first USP, else the positioning; 3. the offer's rational benefit, else «Что получает клиент»;
/// 4. the positioning basis, else the USP uniqueness; 5. the audience need, else the JTBD result.
///
/// Trailing punctuation is cut and every sentence ends with «.»; the name leads the first sentence.
/// The descriptor is the positioning category, else the first keyword without the name. No sources → "".
pub fn synthesize(name: &str, s: &Sources) -> String {
    if s.names().is_empty() {
        return String::new();
    }
    let name = name.trim();
    let offer = s.offers.first();
    let usp = s.usp.first();
    let positioning = s.positioning.first();
    let descriptor = positioning
        .map(|p| p.category.trim())
        .filter(|c| !c.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            s.keywords
                .iter()
                .find(|k| !lower(k).contains(&lower(name)))
                .cloned()
        })
        .unwrap_or_default();
    let first = |v: Option<&str>| {
        v.map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    let lead = first(offer.map(|o| o.unified.as_str()))
        .or_else(|| first(Some(&s.catalog)))
        .unwrap_or_else(|| {
            if descriptor.is_empty() {
                name.to_owned()
            } else {
                format!("{name} — {descriptor}")
            }
        });
    let candidates = [
        Some(lead),
        first(usp.map(|u| u.unified.as_str()))
            .or_else(|| first(positioning.map(|p| p.unified.as_str()))),
        first(offer.map(|o| o.rational.as_str()))
            .or_else(|| first(usp.map(|u| u.client_gets.as_str()))),
        first(positioning.map(|p| p.basis.as_str()))
            .or_else(|| first(usp.map(|u| u.uniqueness.as_str()))),
        first(s.audience.first().map(|a| a.need_response.as_str()))
            .or_else(|| first(s.jtbd.first().map(|j| j.result.as_str()))),
    ];
    let mut seen = Vec::new();
    let mut sentences: Vec<String> = Vec::new();
    for c in candidates.into_iter().flatten() {
        let v = c
            .trim()
            .trim_end_matches(|ch: char| ch.is_whitespace() || ".!?;".contains(ch));
        let key = lower(v).split_whitespace().collect::<Vec<_>>().join(" ");
        if key.is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key);
        sentences.push(v.to_owned());
    }
    let Some(head) = sentences.first_mut() else {
        return String::new();
    };
    if !name.is_empty() && !lower(head).contains(&lower(name)) {
        let mut chars = head.chars();
        let initial: String = chars
            .next()
            .map(|c| c.to_lowercase().collect())
            .unwrap_or_default();
        *head = format!("{name} — {initial}{}", chars.as_str());
    }
    sentences
        .iter()
        .map(|s| format!("{s}."))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What is stored for a product. `draft: None` = no draft of its own (shows the approved text, else the synthesis).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    pub draft: Option<String>,
    pub approved: Option<String>,
    pub approved_signature: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// «Источники обновились · проверьте формулировку».
    SourcesChanged,
    /// «Правки сохранены как черновик».
    Edited,
    /// «Утверждено для всех каналов».
    Approved,
    /// «Черновик из анализа · проверьте и утвердите».
    Draft,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub draft: String,
    pub approved: Option<String>,
    pub status: BlockStatus,
    pub note: Note,
    pub needs_approval: bool,
}

fn edited(r: &Record) -> bool {
    match (&r.approved, &r.draft) {
        (Some(a), Some(d)) => d.trim() != a.trim(),
        _ => false,
    }
}

/// The editor state: draft = own draft, else the approved text, else the synthesis. Status: no approved text →
/// «В работе» with a draft, else «Не начато»; approved → «Готово» unless edited or the sources changed since.
pub fn view(record: &Record, proposal: &str, signature: &str) -> View {
    let approved = record.approved.clone().filter(|a| !a.trim().is_empty());
    let draft = match (&record.draft, &approved) {
        (Some(d), _) => d.clone(),
        (None, Some(a)) => a.clone(),
        (None, None) => proposal.to_owned(),
    };
    let edited = approved.is_some() && edited(record);
    let changed = approved.is_some()
        && record
            .approved_signature
            .as_deref()
            .is_some_and(|s| s != signature);
    let status = match (&approved, edited || changed) {
        (None, _) if draft.trim().is_empty() => BlockStatus::NotStarted,
        (None, _) | (Some(_), true) => BlockStatus::InProgress,
        (Some(_), false) => BlockStatus::Ready,
    };
    let note = if changed {
        Note::SourcesChanged
    } else if edited {
        Note::Edited
    } else if approved.is_some() {
        Note::Approved
    } else {
        Note::Draft
    };
    let needs_approval = !draft.trim().is_empty() && (approved.is_none() || edited || changed);
    View {
        draft,
        approved,
        status,
        note,
        needs_approval,
    }
}

impl Part {
    /// Complete when an approved text is unedited (a source change alone keeps it complete);
    /// touched when there is an approved text or a non-empty draft of its own.
    pub fn of_description(r: Option<&Record>) -> Part {
        let Some(r) = r else { return Part::default() };
        let approved = r.approved.as_deref().is_some_and(|a| !a.trim().is_empty());
        Part {
            complete: approved && !edited(r),
            touched: approved || r.draft.as_deref().is_some_and(|d| !d.trim().is_empty()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> String {
        v.to_owned()
    }

    fn rich() -> Sources {
        Sources {
            catalog: s("Зерно из Сидамо"),
            audience: vec![AudienceSource {
                unified: s("Домашние бариста"),
                need_response: s("Реагирует на свежую обжарку"),
            }],
            positioning: vec![PositioningSource {
                unified: s("Самый свежий кофе в городе"),
                category: s("кофе в зёрнах"),
                key_difference: s("обжарка под заказ"),
                basis: s("Обжариваем в день отправки!"),
            }],
            usp: vec![UspSource {
                unified: s("Свежая обжарка за 24 часа"),
                client_gets: s("Яркий вкус"),
                ..Default::default()
            }],
            offers: vec![OfferSource {
                unified: s("Эфиопия с доставкой за день"),
                rational: s("Экономия на доставке."),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn product_description_synthesis() {
        assert_eq!(synthesize("Эфиопия", &Sources::default()), "");
        assert_eq!(
            synthesize("Эфиопия", &rich()),
            "Эфиопия с доставкой за день. Свежая обжарка за 24 часа. Экономия на доставке. \
             Обжариваем в день отправки. Реагирует на свежую обжарку."
        );
        // No offer: the catalog leads, prefixed by the name with a lowercase start.
        let mut no_offer = rich();
        no_offer.offers.clear();
        no_offer.usp.clear();
        assert_eq!(
            synthesize("Эфиопия", &no_offer),
            "Эфиопия — зерно из Сидамо. Самый свежий кофе в городе. Обжариваем в день отправки. \
             Реагирует на свежую обжарку."
        );
        // Only keywords: name — first keyword without the name; duplicates dropped.
        let keywords = Sources {
            keywords: vec![s("эфиопия кофе"), s("кофе в зёрнах")],
            jtbd: vec![JtbdSource {
                sentence: s("Когда…"),
                result: s("Эфиопия — кофе в зёрнах!"),
            }],
            ..Default::default()
        };
        assert_eq!(synthesize("Эфиопия", &keywords), "Эфиопия — кофе в зёрнах.");
        assert_eq!(
            rich().names(),
            ["Каталог", "ЦА", "Позиционирование", "УТП", "Оффер и выгоды"]
        );
    }

    #[test]
    fn product_description_status() {
        let sig = rich().signature();
        assert_ne!(sig, Sources::default().signature());
        // Nothing stored: the synthesis is the draft.
        let v = view(&Record::default(), "Черновик.", &sig);
        assert_eq!(
            (v.draft.as_str(), v.status, v.note),
            ("Черновик.", BlockStatus::InProgress, Note::Draft)
        );
        assert!(v.needs_approval);
        assert_eq!(
            view(&Record::default(), "", &sig).status,
            BlockStatus::NotStarted
        );
        // A cleared draft stays cleared.
        let cleared = Record {
            draft: Some(String::new()),
            ..Default::default()
        };
        assert_eq!(view(&cleared, "Черновик.", &sig).draft, "");
        // Approved, unedited.
        let approved = Record {
            draft: None,
            approved: Some(s("Текст.")),
            approved_signature: Some(sig.clone()),
        };
        let v = view(&approved, "Другое.", &sig);
        assert_eq!(
            (v.draft.as_str(), v.status, v.note),
            ("Текст.", BlockStatus::Ready, Note::Approved)
        );
        assert!(!v.needs_approval);
        assert_eq!(
            Part::of_description(Some(&approved)),
            Part {
                complete: true,
                touched: true
            }
        );
        // Sources changed: in progress, but the part stays complete.
        let v = view(&approved, "Другое.", "0");
        assert_eq!(
            (v.status, v.note, v.needs_approval),
            (BlockStatus::InProgress, Note::SourcesChanged, true)
        );
        // Edited after approval.
        let edited = Record {
            draft: Some(s("Текст 2.")),
            ..approved.clone()
        };
        let v = view(&edited, "", &sig);
        assert_eq!((v.status, v.note), (BlockStatus::InProgress, Note::Edited));
        assert_eq!(
            Part::of_description(Some(&edited)),
            Part {
                complete: false,
                touched: true
            }
        );
        assert_eq!(Part::of_description(None), Part::default());
    }
}
