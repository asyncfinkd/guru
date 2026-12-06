//! Gate 5 «Стратегия и прогнозирование» · Компания: «Маркетинговая воронка 5A»
//! (docs/domain/02-gates-3-5.md «Маркетинговая воронка 5A · Компания (live 2.3.526)»).
//!
//! Per stage A1–A5 a «Текущий прогноз» checklist of upstream sources: each item is ready only when its source block
//! is «Готово»; the stage is complete when it has items and all are ready. The statuses themselves come from the
//! source blocks' own rules (Gate 0 block statuses, Gate 1 «Сравнение проектов», Gate 2 «Яндекс Метрика ·
//! Компания», the Gate 0 legal rules); this module only arranges them. Some items carry a fact read from Gate 0
//! («Гипотеза · …», «Подтверждённый источник · …»). The «Показатели» rail lists the stage's metrics; no
//! measurement source is ported, so every metric is «Недостаточно данных».

use serde::Serialize;
use std::collections::HashSet;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::gate0::BlockStatus;
use crate::keyword::Phrase;

/// A 5A stage, in order (A1–A5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = FunnelStageKey)]
pub enum Stage {
    Aware,
    Appeal,
    Ask,
    Act,
    Advocate,
}

impl Stage {
    pub const ALL: [Stage; 5] = [
        Stage::Aware,
        Stage::Appeal,
        Stage::Ask,
        Stage::Act,
        Stage::Advocate,
    ];

    /// «Показатели» of the stage (legacy `gsfV14Stage`).
    pub fn metrics(self) -> &'static [Metric] {
        use Metric::*;
        match self {
            Stage::Aware => &[Impressions, Spend],
            Stage::Appeal => &[Clicks, Cpc, Ctr],
            Stage::Ask => &[Leads, ClickToLead, Cpl],
            Stage::Act => &[Sales, Cpa, Revenue, Profit],
            Stage::Advocate => &[Referrals, RepeatSales],
        }
    }
}

/// A metric of the «Показатели» rail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = FunnelMetric)]
pub enum Metric {
    Impressions,
    Spend,
    Clicks,
    Cpc,
    Ctr,
    Leads,
    ClickToLead,
    Cpl,
    Sales,
    Cpa,
    Revenue,
    Profit,
    Referrals,
    RepeatSales,
}

/// An upstream source of the checklist (legacy `gate3-readonly-5a.js` `companyStages`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = FunnelSource)]
pub enum Source {
    /// «Цель бренда» — Gate 0 block.
    BrandPurpose,
    /// «ЦА компании» — Gate 0 «Сегментация».
    Segmentation,
    /// «SMM-стратегия компании» — Gate 3; never «Готово» on live.
    SmmStrategy,
    /// «Каналы» — Gate 3 company channels; never «Готово» on live.
    Channels,
    /// «Позиционирование бренда» — Gate 0 block.
    Positioning,
    /// «Оффер и CTA» — Gate 0 block.
    Offer,
    /// «Обязательные страницы сайта» — Gate 0 «Платформа» (home, catalog, contacts).
    SitePages,
    /// «Сравнение проектов · Компания» — Gate 1 block.
    ProjectComparison,
    /// «Блок доверия на сайте» — Gate 0 «Платформа».
    TrustBlock,
    /// «Фундамент ключевых слов» — Gate 0 block.
    KeywordFoundation,
    /// «Яндекс Метрика · Компания» — Gate 2 service.
    Metrika,
    /// «Юридические страницы» — Gate 0 «Платформа», legal rules.
    LegalPages,
    /// Product «Сегмент ЦА» — Gate 0 «Продукт, сегмент и задача клиента».
    ProductSegment,
    /// Product «JTBD» — the same block.
    ProductJtbd,
    /// Product «Каналы привлечения» — Gate 3 product campaigns.
    ProductChannels,
    /// Product «Медийная реклама» — Gate 3 product media campaigns.
    ProductMedia,
    /// Product «SMM и посевы» — Gate 3 product social campaigns.
    ProductPaidSocial,
    /// Product «Позиционирование» — Gate 0 product block.
    ProductPositioning,
    /// Product «УТП» — Gate 0 product block.
    ProductUsp,
    /// Product «Оффер и CTA» — Gate 0 product block.
    ProductOffer,
    /// Product «Мини-версия поисковой выдачи» — Gate 1 «Сравнение проектов · Продукт/Услуга».
    ProductSerp,
    /// Product «Сравнение с конкурентами» — the same Gate 1 block.
    ProductComparison,
    /// Product «Спрос / ключевые слова» — Gate 1 product demand; legacy hard-codes «not ready».
    ProductDemand,
    /// Product «Посадочная страница» — Gate 2 «Посадочная товара».
    ProductLanding,
    /// Product «Доставка и оплата» — Gate 1 «Карточка товара», section «Доставка».
    ProductDelivery,
    /// Product «Яндекс Метрика · Продукт» — Gate 2 service.
    ProductMetrika,
    /// Product «Кампании продукта» — Gate 3 product campaigns.
    ProductCampaigns,
}

/// How sure a fact is («Гипотеза» / «Противоречие» / «Подтверждённый источник»).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = FunnelCertainty)]
pub enum Certainty {
    Hypothesis,
    Conflict,
    Confirmed,
}

/// A value read from the source, shown instead of the gap: «<certainty> · <items joined by « · »>».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = FunnelFact)]
pub struct Fact {
    pub certainty: Certainty,
    /// At most [`FACT_ITEMS`] values.
    pub items: Vec<String>,
}

/// A list fact shows its first four values (legacy `gsfV14Evidence`).
pub const FACT_ITEMS: usize = 4;

/// One checklist line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = FunnelEntry)]
pub struct Entry {
    pub source: Source,
    /// «Готовность подтверждена», else «Требует проверки».
    pub ready: bool,
    pub fact: Option<Fact>,
}

/// One stage A1–A5.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[schema(as = FunnelStage)]
pub struct StageView {
    pub stage: Stage,
    /// Items and all ready: «Готовность подтверждена», else «Требует проверки».
    pub complete: bool,
    /// Not ready first, then ready (each in source order). Empty → «Нет подтверждённых инструментов.»
    pub entries: Vec<Entry>,
    pub metrics: Vec<Metric>,
}

/// An active company segment as the facts read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentRef<'a> {
    pub id: Uuid,
    pub unified: Option<&'a str>,
    pub is_primary: bool,
}

/// A company offer as the facts read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfferRef<'a> {
    pub segment_id: Option<Uuid>,
    pub unified: Option<&'a str>,
}

/// What the checklist reads from the sources.
#[derive(Debug, Clone)]
pub struct CompanySources<'a> {
    pub brand_purpose: BlockStatus,
    pub segmentation: BlockStatus,
    pub positioning: BlockStatus,
    pub offer: BlockStatus,
    pub keyword_foundation: BlockStatus,
    pub comparison: BlockStatus,
    /// The Gate 2 «Яндекс Метрика · Компания» service is «Готово».
    pub metrika_ready: bool,
    /// [`crate::platform::legal_ready`].
    pub legal_ready: bool,
    /// The «Цель бренда» text.
    pub brand_value: Option<&'a str>,
    /// Active company segments in list order.
    pub segments: &'a [SegmentRef<'a>],
    /// Company offers in list order.
    pub offers: &'a [OfferRef<'a>],
    /// «Фундамент ключевых слов» phrases.
    pub phrases: &'a [Phrase],
}

pub(crate) fn text(v: Option<&str>) -> Option<String> {
    v.map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub(crate) fn single(certainty: Certainty, value: Option<&str>) -> Option<Fact> {
    text(value).map(|v| Fact {
        certainty,
        items: vec![v],
    })
}

/// The facts of the company (legacy `g4MessageCompanyFacts`, the keys `gsfV14Evidence` reads):
/// - brand: the «Цель бренда» text, a hypothesis;
/// - audience: the first offer's segment, else the first segment (primary first); a conflict when that offer names
///   a segment that is no longer active, else a hypothesis (segments have no confirmation in the rewrite);
/// - offer: the first offer's text; a conflict as above, else a hypothesis (offers have no versions to verify);
/// - keywords: the confirmed phrases (trimmed, without case-insensitive repeats), a confirmed source.
pub struct Facts {
    pub brand: Option<Fact>,
    pub audience: Option<Fact>,
    pub offer: Option<Fact>,
    pub keywords: Option<Fact>,
}

pub fn facts(s: &CompanySources<'_>) -> Facts {
    let mut segments: Vec<&SegmentRef<'_>> = s.segments.iter().collect();
    segments.sort_by_key(|seg| !seg.is_primary);
    let offer = s.offers.first();
    let matches = offer
        .and_then(|o| o.segment_id)
        .is_none_or(|id| segments.iter().any(|seg| seg.id == id));
    let segment = offer
        .and_then(|o| o.segment_id)
        .and_then(|id| segments.iter().find(|seg| seg.id == id))
        .or_else(|| segments.first());
    let certainty = if matches {
        Certainty::Hypothesis
    } else {
        Certainty::Conflict
    };
    let mut seen = HashSet::new();
    let phrases: Vec<String> = s
        .phrases
        .iter()
        .filter(|p| p.confirmed)
        .filter_map(|p| text(Some(&p.value)))
        .filter(|v| seen.insert(v.to_lowercase()))
        .collect();
    Facts {
        brand: single(Certainty::Hypothesis, s.brand_value),
        audience: single(certainty, segment.and_then(|seg| seg.unified)),
        offer: single(certainty, offer.and_then(|o| o.unified)),
        keywords: (!phrases.is_empty()).then(|| Fact {
            certainty: Certainty::Confirmed,
            items: phrases.into_iter().take(FACT_ITEMS).collect(),
        }),
    }
}

/// The five company stages.
pub fn company_stages(s: &CompanySources<'_>) -> Vec<StageView> {
    let f = facts(s);
    let ready = |st: BlockStatus| st == BlockStatus::Ready;
    let entry = |source, ready, fact| Entry {
        source,
        ready,
        fact,
    };
    Stage::ALL
        .into_iter()
        .map(|stage| {
            let items: Vec<Entry> = match stage {
                Stage::Aware => vec![
                    entry(
                        Source::BrandPurpose,
                        ready(s.brand_purpose),
                        f.brand.clone(),
                    ),
                    entry(
                        Source::Segmentation,
                        ready(s.segmentation),
                        f.audience.clone(),
                    ),
                    entry(Source::SmmStrategy, false, None),
                    entry(Source::Channels, false, None),
                ],
                Stage::Appeal => vec![
                    entry(Source::Positioning, ready(s.positioning), None),
                    entry(Source::Offer, ready(s.offer), f.offer.clone()),
                    // The platform pages have no status in the rewrite (the live «Платформа» no longer edits it).
                    entry(Source::SitePages, false, None),
                ],
                Stage::Ask => vec![
                    entry(
                        Source::KeywordFoundation,
                        ready(s.keyword_foundation),
                        f.keywords.clone(),
                    ),
                    entry(Source::ProjectComparison, ready(s.comparison), None),
                    entry(Source::TrustBlock, false, None),
                ],
                Stage::Act => vec![
                    entry(Source::Metrika, s.metrika_ready, None),
                    entry(Source::LegalPages, s.legal_ready, None),
                ],
                // Confirmed tools of the company: legacy reads them from its own saved archive, which the rewrite
                // does not have.
                Stage::Advocate => Vec::new(),
            };
            let complete = !items.is_empty() && items.iter().all(|e| e.ready);
            let (done, open): (Vec<Entry>, Vec<Entry>) = items.into_iter().partition(|e| e.ready);
            StageView {
                stage,
                complete,
                entries: open.into_iter().chain(done).collect(),
                metrics: stage.metrics().to_vec(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sources<'a>(
        segments: &'a [SegmentRef<'a>],
        offers: &'a [OfferRef<'a>],
        phrases: &'a [Phrase],
    ) -> CompanySources<'a> {
        CompanySources {
            brand_purpose: BlockStatus::NotStarted,
            segmentation: BlockStatus::NotStarted,
            positioning: BlockStatus::NotStarted,
            offer: BlockStatus::NotStarted,
            keyword_foundation: BlockStatus::NotStarted,
            comparison: BlockStatus::NotStarted,
            metrika_ready: false,
            legal_ready: false,
            brand_value: None,
            segments,
            offers,
            phrases,
        }
    }

    fn phrase(v: &str, confirmed: bool) -> Phrase {
        Phrase {
            value: v.into(),
            confirmed,
        }
    }

    fn keys(v: &StageView) -> Vec<Source> {
        v.entries.iter().map(|e| e.source).collect()
    }

    /// 02 «Маркетинговая воронка 5A · Компания»: the item list per stage, as on the live site.
    #[test]
    fn marketing_funnel_5a_company_item_list() {
        let s = sources(&[], &[], &[]);
        let stages = company_stages(&s);
        assert_eq!(
            stages.iter().map(|v| v.stage).collect::<Vec<_>>(),
            Stage::ALL
        );
        assert_eq!(
            keys(&stages[0]),
            [
                Source::BrandPurpose,
                Source::Segmentation,
                Source::SmmStrategy,
                Source::Channels
            ]
        );
        assert_eq!(
            keys(&stages[1]),
            [Source::Positioning, Source::Offer, Source::SitePages]
        );
        assert_eq!(
            keys(&stages[2]),
            [
                Source::KeywordFoundation,
                Source::ProjectComparison,
                Source::TrustBlock
            ]
        );
        assert_eq!(keys(&stages[3]), [Source::Metrika, Source::LegalPages]);
        assert!(stages[4].entries.is_empty());
        assert!(stages.iter().all(|v| !v.complete));
        assert_eq!(stages[0].metrics, [Metric::Impressions, Metric::Spend]);
        assert_eq!(
            stages[3].metrics,
            [Metric::Sales, Metric::Cpa, Metric::Revenue, Metric::Profit]
        );
    }

    /// 02 «Маркетинговая воронка 5A · Компания»: ready items move after the open ones; a stage is complete when it
    /// has items and all are ready (A5 without items never is).
    #[test]
    fn marketing_funnel_5a_company_stage_status() {
        let mut s = sources(&[], &[], &[]);
        s.keyword_foundation = BlockStatus::Ready;
        let stages = company_stages(&s);
        assert_eq!(
            keys(&stages[2]),
            [
                Source::ProjectComparison,
                Source::TrustBlock,
                Source::KeywordFoundation
            ]
        );
        assert!(stages[2].entries[2].ready);
        s.metrika_ready = true;
        s.legal_ready = true;
        let stages = company_stages(&s);
        assert!(stages[3].complete);
        assert!(!stages[4].complete);
        // In progress is not ready.
        s.comparison = BlockStatus::InProgress;
        assert!(
            !company_stages(&s)[2]
                .entries
                .iter()
                .any(|e| e.source == Source::ProjectComparison && e.ready)
        );
    }

    /// 02 «Маркетинговая воронка 5A · Компания»: facts — the brand text, the offer's segment, the offer, the first
    /// four confirmed phrases.
    #[test]
    fn marketing_funnel_5a_company_facts() {
        let (a, b, gone) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
        let segments = [
            SegmentRef {
                id: a,
                unified: Some("Семьи"),
                is_primary: false,
            },
            SegmentRef {
                id: b,
                unified: Some(" Офисы "),
                is_primary: true,
            },
        ];
        let phrases = [
            phrase("купить пиццу", true),
            phrase("Купить пиццу ", true),
            phrase("пицца рядом", false),
            phrase("доставка пиццы", true),
            phrase("пицца 1", true),
            phrase("пицца 2", true),
            phrase("пицца 3", true),
        ];
        let mut s = sources(&segments, &[], &phrases);
        s.brand_value = Some("Тёплый ужин");
        let f = facts(&s);
        assert_eq!(
            f.brand,
            Some(Fact {
                certainty: Certainty::Hypothesis,
                items: vec!["Тёплый ужин".into()]
            })
        );
        // No offer: the primary segment.
        assert_eq!(f.audience.unwrap().items, ["Офисы"]);
        assert_eq!(f.offer, None);
        let k = f.keywords.unwrap();
        assert_eq!(k.certainty, Certainty::Confirmed);
        assert_eq!(
            k.items,
            ["купить пиццу", "доставка пиццы", "пицца 1", "пицца 2"]
        );

        // The first offer's segment wins.
        let offers = [OfferRef {
            segment_id: Some(a),
            unified: Some("Пицца за 30 минут"),
        }];
        let s = sources(&segments, &offers, &[]);
        let f = facts(&s);
        assert_eq!(f.audience.unwrap().items, ["Семьи"]);
        assert_eq!(f.offer.unwrap().certainty, Certainty::Hypothesis);
        assert_eq!(f.keywords, None);

        // An offer of a segment that is gone: a conflict, the primary segment shown.
        let offers = [OfferRef {
            segment_id: Some(gone),
            unified: Some("Пицца"),
        }];
        let s = sources(&segments, &offers, &[]);
        let f = facts(&s);
        let audience = f.audience.unwrap();
        assert_eq!(audience.certainty, Certainty::Conflict);
        assert_eq!(audience.items, ["Офисы"]);
        assert_eq!(f.offer.unwrap().certainty, Certainty::Conflict);

        // Facts reach their entries.
        let stages = company_stages(&s);
        assert!(stages[0].entries[1].fact.is_some());
        assert!(stages[1].entries[1].fact.is_some());
    }
}
