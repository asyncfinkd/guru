//! Pure rules of the Gate 3 message block (React `message-logic.tsx` and
//! `creative-editor.tsx`).

use guru_contracts::{
    ApprovedCreative, CreativeContent, CreativeMediaKind, CreativeView, GateSlug, MessageFact,
    MessageFactId, MessageReview, MessageReviewVerdict, MessageStage, MessageStageView,
};

/// «Методологическая основа»: the references, in the order of the live block.
pub const METHODS: [(&str, &str); 6] = [
    (
        "kotler",
        "https://www.pearson.com/en-us/subject-catalog/p/marketing-management/P200000010451/9780138277505",
    ),
    (
        "fiveA",
        "https://www.wiley.com/en-us/marketing-4.0-moving-from-traditional-to-digital-p-9781119341147",
    ),
    (
        "christensen",
        "https://www.christenseninstitute.org/theory/jobs-to-be-done/",
    ),
    (
        "jung",
        "https://www.loc.gov/exhibits/red-book-of-carl-jung/jungs-cultural-legacy.html",
    ),
    (
        "bernays",
        "https://www.gutenberg.org/files/61364/61364-h/61364-h.htm",
    ),
    (
        "apple",
        "https://stevejobsarchive.com/artifact/the-apple-marketing-philosophy",
    ),
];

pub const VERDICTS: [MessageReviewVerdict; 4] = [
    MessageReviewVerdict::Ready,
    MessageReviewVerdict::Partial,
    MessageReviewVerdict::Unconfirmed,
    MessageReviewVerdict::Conflict,
];

fn company_anchor(id: MessageFactId) -> Option<&'static str> {
    use MessageFactId::*;
    Some(match id {
        Brand | Result => "gate0-block-brand-purpose",
        Goal | Metric | Forecast => "gate0-block-project-goal",
        Audience | Problem | CompanySegments => "gate0-block-segmentation",
        Difference => "gate0-block-positioning",
        Usp => "gate0-block-usp",
        Offer | Action | Benefit | Emotion | Proof | CompanyOffers => "gate0-block-offer",
        Demand | Intent => "gate0-block-keyword-foundation",
        CompanyProfile => "gate0-block-basic-info",
        Observations => "analytics-company-demand",
        Competitors | MarketNotes => "analytics-company-comparison",
        Route | RouteCheck => "g2-company-domain",
        LeadCheck => "g2-company-leads",
        MetricCheck => "g2-company-yandex-metrika",
        _ => return None,
    })
}

fn product_anchor(id: MessageFactId) -> Option<&'static str> {
    use MessageFactId::*;
    Some(match id {
        Brand => "gate0-block-brand-purpose",
        Goal => "gate0-block-project-goal",
        Observations => "product-demand-block",
        Price => "product-card-price",
        ProductCardDescription => "product-card-description",
        Result => "product-card-result",
        Proof => "product-card-conditions",
        Competitors | MarketNotes => "product-comparison-block",
        Ltv | Repeat => "product-customer-lifecycle",
        Metric | Forecast => "unit-economics-block",
        Route | RouteCheck => "g2-product-landing",
        LeadCheck => "g2-product-lead",
        MetricCheck => "g2-group-yandex",
        _ => return None,
    })
}

/// The gate page and the block of a fact's field; `None` when it has no page.
pub fn target(product: bool, fact: &MessageFact) -> Option<(GateSlug, Option<&'static str>)> {
    let gate = fact.gate?;
    let anchor = if product {
        product_anchor(fact.id)
            .or_else(|| (gate == GateSlug::StartingPoint).then_some("gate0-block-product"))
    } else {
        company_anchor(fact.id)
    };
    Some((gate, anchor))
}

/// Facts that a product takes from its unit economics.
pub fn from_unit_economics(id: MessageFactId) -> bool {
    use MessageFactId::*;
    matches!(id, Ltv | Repeat | Metric | Forecast)
}

/// How many questions have each verdict, without those that none has.
pub fn tally(review: &[MessageReview]) -> Vec<(MessageReviewVerdict, usize)> {
    VERDICTS
        .into_iter()
        .map(|verdict| {
            let count = review.iter().filter(|row| row.verdict == verdict).count();
            (verdict, count)
        })
        .filter(|(_, count)| *count > 0)
        .collect()
}

/// The editor starts from the approved version, else from the proposal.
pub fn first_draft(view: &CreativeView) -> CreativeContent {
    if let Some(approved) = &view.approved {
        return approved.content.clone();
    }
    let proposal = &view.proposal;
    CreativeContent {
        headline: proposal.headline.clone(),
        description: proposal.description.clone(),
        call_to_action: proposal.call_to_action.clone(),
        media_kind: CreativeMediaKind::Photo,
        media_url: String::new(),
        landing_url: proposal.landing_url.clone(),
    }
}

/// An approved version that is still current needs no second approval.
pub fn is_approved(draft: &CreativeContent, approved: Option<&ApprovedCreative>) -> bool {
    approved.is_some_and(|version| !version.stale && version.content == *draft)
}

/// The chosen texts of the stages, offered for the description.
pub fn chosen_texts(stages: &[MessageStageView]) -> Vec<(MessageStage, String)> {
    stages
        .iter()
        .filter_map(|stage| {
            let text = &stage.variants.get(stage.selected? as usize)?.text;
            (!text.is_empty()).then(|| (stage.stage, text.clone()))
        })
        .collect()
}

pub fn is_web_address(url: &str) -> bool {
    url.starts_with("http:") || url.starts_with("https:")
}

/// A direct video file, which the page can play itself.
pub fn is_video_file(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    [".mp4", ".webm", ".mov"].iter().any(|extension| {
        url.match_indices(extension).any(|(at, found)| {
            let rest = &url[at + found.len()..];
            rest.is_empty() || rest.starts_with('?')
        })
    })
}

/// JavaScript's `text.length`, which the counter shows.
pub fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::{CreativeProposal, MessageFactStatus, MessageVariant, Uuid};

    fn fact(id: MessageFactId, gate: Option<GateSlug>) -> MessageFact {
        MessageFact {
            full_text: false,
            gate,
            gate_number: None,
            id,
            items: vec![],
            label: String::new(),
            preview: String::new(),
            status: MessageFactStatus::Confirmed,
            status_label: String::new(),
            value: String::new(),
        }
    }

    fn content(headline: &str) -> CreativeContent {
        CreativeContent {
            headline: headline.into(),
            description: "d".into(),
            call_to_action: "c".into(),
            media_kind: CreativeMediaKind::Video,
            media_url: "https://a.example/b.mp4".into(),
            landing_url: "https://a.example".into(),
        }
    }

    #[test]
    fn a_fact_opens_the_block_of_its_scope() {
        let gate = GateSlug::StartingPoint;
        let of = |product, id| target(product, &fact(id, Some(gate)));
        let company = Some((gate, Some("gate0-block-usp")));
        assert_eq!(of(false, MessageFactId::Usp), company);
        // A product's own fields are in its Gate 0 block.
        let product = Some((gate, Some("gate0-block-product")));
        assert_eq!(of(true, MessageFactId::Usp), product);
        assert_eq!(of(false, MessageFactId::Positioning), Some((gate, None)));
        let analytics = fact(MessageFactId::SiteOffer, Some(GateSlug::Analytics));
        assert_eq!(target(true, &analytics), Some((GateSlug::Analytics, None)));
        assert_eq!(target(true, &fact(MessageFactId::Usp, None)), None);
    }

    #[test]
    fn the_editor_starts_from_the_approved_version() {
        let mut view = CreativeView {
            approved: None,
            proposal: CreativeProposal {
                call_to_action: "Купить".into(),
                description: String::new(),
                headline: "Кофе".into(),
                landing_url: String::new(),
            },
            source_revision: "1".into(),
        };
        let draft = first_draft(&view);
        assert_eq!(draft.headline, "Кофе");
        assert_eq!(draft.media_kind, CreativeMediaKind::Photo);
        assert!(!is_approved(&draft, None));
        let mut approved = ApprovedCreative {
            approved_at: Default::default(),
            content: content("Чай"),
            id: Uuid::nil(),
            stale: false,
        };
        view.approved = Some(approved.clone());
        let draft = first_draft(&view);
        assert!(is_approved(&draft, Some(&approved)));
        assert!(!is_approved(&content("Сок"), Some(&approved)));
        approved.stale = true;
        assert!(!is_approved(&draft, Some(&approved)));
    }

    #[test]
    fn only_filled_choices_are_offered() {
        let stage = |stage, selected, text: &str| MessageStageView {
            price_review_required: false,
            selected,
            stage,
            variants: vec![MessageVariant {
                excerpt: String::new(),
                text: text.into(),
            }],
        };
        let stages = [
            stage(MessageStage::Discover, Some(0), "Кофе"),
            stage(MessageStage::Consider, None, "Чай"),
            stage(MessageStage::Return, Some(0), ""),
        ];
        let offered = chosen_texts(&stages);
        assert_eq!(offered, [(MessageStage::Discover, "Кофе".to_owned())]);
    }

    #[test]
    fn media_addresses_match_the_reference_patterns() {
        assert!(is_web_address("https://a.example"));
        assert!(!is_web_address("ftp://a.example") && !is_web_address("httpx"));
        assert!(is_video_file("https://a.example/B.MP4"));
        assert!(is_video_file("https://a.example/a.mov.webm?x=1"));
        assert!(!is_video_file("https://a.example/a.mp4#t=1"));
        assert_eq!(length("Кофе ☕🚀"), 8);
    }
}
