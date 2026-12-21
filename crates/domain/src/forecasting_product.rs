//! Gate 5 «Стратегия и прогнозирование» · Продукт/Услуга: «Маркетинговая воронка 5A» of one product
//! (docs/domain/02-gates-3-5.md «Прогноз · Продукт/Услуга (live 2.3.526)»).
//!
//! Legacy `gate3-readonly-5a.js` `productStages`, read by `gate8-workbench.js` `gsfV14Evidence`. The checklist items
//! of a product come from its own source blocks; an item is ready only when its source is «Готово». The five Gate 0
//! items share the status of the product block «Продукт, сегмент и задача клиента». Gate 3 product campaigns are not
//! ported, so «Каналы привлечения», «Медийная реклама», «SMM и посевы» and «Кампании продукта» stay open (legacy: an
//! empty set is «not ready»); «Спрос / ключевые слова» is open by rule.

use crate::forecasting_funnel::{Certainty, Entry, Fact, Source, Stage, StageView, single};
use crate::gate0::BlockStatus;

/// What the product checklist reads.
#[derive(Debug, Clone, Default)]
pub struct ProductSources<'a> {
    /// The product's «Продукт, сегмент и задача клиента» status.
    pub foundation: BlockStatus,
    /// Gate 1 «Сравнение проектов · Продукт/Услуга».
    pub comparison: BlockStatus,
    /// Gate 2 «Посадочная товара» is «Готово» or «Не требуется».
    pub landing_ready: bool,
    /// Gate 1 «Карточка товара» of the product: `None` without a page, else the «Доставка» section is «Реализовано».
    pub delivery_ready: Option<bool>,
    /// Gate 2 «Яндекс Метрика · Продукт/Услуга» is «Готово».
    pub metrika_ready: bool,
    pub metrika_evidence: Option<&'a str>,
    /// The segment the product uses (its own choice, else the company's), unified wording.
    pub segment: Option<&'a str>,
    /// The first JTBD sentence.
    pub jtbd: Option<&'a str>,
    /// The product's own positioning, unified wording.
    pub positioning: Option<&'a str>,
    /// The product's own USP, unified wording.
    pub usp: Option<&'a str>,
    /// The first product offer, unified wording.
    pub offer: Option<&'a str>,
}

/// The five product stages (legacy `productStages` → `stageModels`): open items first, then ready ones.
pub fn product_stages(s: &ProductSources<'_>) -> Vec<StageView> {
    let base = s.foundation == BlockStatus::Ready;
    let fact = |v: Option<&str>| single(Certainty::Hypothesis, v);
    let entry = |source, ready, fact: Option<Fact>| Entry {
        source,
        ready,
        fact,
    };
    let comparison = s.comparison == BlockStatus::Ready;
    Stage::ALL
        .into_iter()
        .map(|stage| {
            let items: Vec<Entry> = match stage {
                Stage::Aware => vec![
                    entry(Source::ProductSegment, base, fact(s.segment)),
                    entry(Source::ProductJtbd, base, fact(s.jtbd)),
                    entry(Source::ProductChannels, false, None),
                    entry(Source::ProductMedia, false, None),
                    entry(Source::ProductPaidSocial, false, None),
                ],
                Stage::Appeal => vec![
                    entry(Source::ProductPositioning, base, fact(s.positioning)),
                    entry(Source::ProductUsp, base, fact(s.usp)),
                    entry(Source::ProductOffer, base, fact(s.offer)),
                    entry(Source::ProductSerp, comparison, None),
                ],
                Stage::Ask => vec![
                    entry(Source::ProductComparison, comparison, None),
                    entry(Source::ProductDemand, false, None),
                ],
                Stage::Act => {
                    let mut v = vec![entry(Source::ProductLanding, s.landing_ready, None)];
                    if let Some(ready) = s.delivery_ready {
                        v.push(entry(Source::ProductDelivery, ready, None));
                    }
                    v.push(entry(
                        Source::ProductMetrika,
                        s.metrika_ready,
                        single(Certainty::Confirmed, s.metrika_evidence),
                    ));
                    v.push(entry(Source::ProductCampaigns, false, None));
                    v
                }
                // Legacy lists saved Gate 3 tools of its old archive here; that data is not migrated.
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

    fn sources(stage: &StageView) -> Vec<Source> {
        stage.entries.iter().map(|e| e.source).collect()
    }

    /// 02 «Прогноз · Продукт/Услуга»: an empty product (live «Маргарита») — every stage open, A5 empty.
    #[test]
    fn product_forecast_funnel_empty_product() {
        let stages = product_stages(&ProductSources::default());
        assert!(stages.iter().all(|s| !s.complete));
        assert_eq!(
            sources(&stages[0]),
            [
                Source::ProductSegment,
                Source::ProductJtbd,
                Source::ProductChannels,
                Source::ProductMedia,
                Source::ProductPaidSocial
            ]
        );
        assert_eq!(
            sources(&stages[1]),
            [
                Source::ProductPositioning,
                Source::ProductUsp,
                Source::ProductOffer,
                Source::ProductSerp
            ]
        );
        assert_eq!(
            sources(&stages[2]),
            [Source::ProductComparison, Source::ProductDemand]
        );
        assert_eq!(
            sources(&stages[3]),
            [
                Source::ProductLanding,
                Source::ProductMetrika,
                Source::ProductCampaigns
            ]
        );
        assert!(stages[4].entries.is_empty());
        assert!(
            stages
                .iter()
                .flat_map(|s| &s.entries)
                .all(|e| e.fact.is_none())
        );
    }

    /// 02 «Прогноз · Продукт/Услуга»: ready items move down, facts replace the gap, a product page adds «Доставка и
    /// оплата».
    #[test]
    fn product_forecast_funnel_statuses_and_facts() {
        let s = ProductSources {
            foundation: BlockStatus::Ready,
            comparison: BlockStatus::Ready,
            landing_ready: true,
            delivery_ready: Some(false),
            metrika_ready: true,
            segment: Some(" Семьи с детьми "),
            jtbd: Some("Когда голоден, клиент хочет пиццу, чтобы поесть."),
            positioning: Some(""),
            ..Default::default()
        };
        let stages = product_stages(&s);
        assert_eq!(
            sources(&stages[0])[..2],
            [Source::ProductChannels, Source::ProductMedia]
        );
        let segment = stages[0]
            .entries
            .iter()
            .find(|e| e.source == Source::ProductSegment)
            .unwrap();
        assert!(segment.ready);
        assert_eq!(
            segment.fact,
            Some(Fact {
                certainty: Certainty::Hypothesis,
                items: vec!["Семьи с детьми".into()]
            })
        );
        assert!(stages[1].complete);
        assert_eq!(
            stages[1]
                .entries
                .iter()
                .find(|e| e.source == Source::ProductPositioning)
                .unwrap()
                .fact,
            None
        );
        assert!(!stages[2].complete);
        assert_eq!(
            sources(&stages[3]),
            [
                Source::ProductDelivery,
                Source::ProductCampaigns,
                Source::ProductLanding,
                Source::ProductMetrika
            ]
        );
    }
}
