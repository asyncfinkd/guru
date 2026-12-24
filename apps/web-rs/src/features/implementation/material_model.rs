//! Pure rules of the prepared materials (React `creative-material-form.tsx`).

use guru_contracts::{
    ApprovedCreative, HistoricalMaterial, MaterialContent, MaterialContext, MaterialContextOptions,
    MaterialOption, MessageStage, PlanRow,
};

/// The content of a form.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub content: MaterialContent,
    /// A stage or a part of the context was set by hand, even if to nothing:
    /// from then on another format keeps the texts.
    pub placed: bool,
}

fn first_sentence(text: &str) -> &str {
    text.split(['.', '!', '?', '\n'])
        .next()
        .unwrap_or_default()
        .trim()
}

/// A new version of the creative for a format: a video opens with the first
/// sentence of the description.
pub fn from_creative(creative: &ApprovedCreative, option: &MaterialOption) -> Draft {
    let source = &creative.content;
    let video = matches!(
        option.row,
        PlanRow::ShortVideo | PlanRow::LongVideo | PlanRow::Stories
    ) || option.platform == "yandex_rsya";
    let opening = match first_sentence(&source.description) {
        "" => &source.headline,
        opening => opening,
    };
    let headline = if video { opening } else { &source.headline };
    let description = if video {
        let parts = [source.headline.as_str(), source.description.as_str()];
        let parts = parts.into_iter().filter(|part| !part.is_empty());
        parts.collect::<Vec<_>>().join(" · ")
    } else {
        source.description.clone()
    };
    Draft {
        content: MaterialContent {
            row: option.row,
            platform: option.platform.clone(),
            headline: headline.chars().take(200).collect(),
            description,
            call_to_action: source.call_to_action.clone(),
            media_kind: source.media_kind,
            media_url: source.media_url.clone(),
            landing_url: source.landing_url.clone(),
            context: None,
            stage: None,
        },
        placed: false,
    }
}

/// An event of the calendar as the start of a version: its own texts, and the
/// format of the draft when the event allows it.
pub fn from_event(
    creative: &ApprovedCreative,
    event: &HistoricalMaterial,
    draft: &MaterialContent,
) -> Option<Draft> {
    let same = event.options.iter().find(|option| is_of(option, draft));
    let mut next = from_creative(creative, same.or(event.options.first())?);
    next.content.headline.clone_from(&event.title);
    if !event.details.is_empty() {
        next.content.description.clone_from(&event.details);
    } else {
        next.content
            .description
            .clone_from(&creative.content.description);
    }
    Some(next)
}

pub fn option_key(row: PlanRow, platform: &str) -> String {
    format!("{}:{platform}", row.as_str())
}

pub fn is_of(option: &MaterialOption, content: &MaterialContent) -> bool {
    option.row == content.row && option.platform == content.platform
}

/// Another format: texts that nobody changed are written anew for it.
pub fn with_option(
    draft: &Draft,
    creative: &ApprovedCreative,
    current: Option<&MaterialOption>,
    next: &MaterialOption,
    keep: bool,
) -> Draft {
    let changed = current.is_none_or(|current| *draft != from_creative(creative, current));
    if !(keep || changed) {
        return from_creative(creative, next);
    }
    let mut draft = draft.clone();
    draft.content.row = next.row;
    draft.content.platform.clone_from(&next.platform);
    draft
}

/// The stage for the chosen audience and objective, once the goal, the segment
/// and, for a product with jobs, the job are known.
pub fn recommended(
    options: &MaterialContextOptions,
    context: Option<&MaterialContext>,
) -> Option<MessageStage> {
    let context = context?;
    options.goal.as_ref()?;
    options
        .segments
        .iter()
        .find(|row| Some(row.id) == context.segment_id)?;
    if options.requires_job {
        options
            .jobs
            .iter()
            .find(|row| Some(row.id) == context.jtbd_id)?;
    }
    let mut suggestions = options.suggestions.iter();
    suggestions
        .find(|row| {
            Some(row.audience) == context.audience && Some(row.objective) == context.objective
        })
        .map(|row| row.stage)
}

/// The text of «Где нажать» and the help page of a platform.
pub fn platform_source(platform: &str) -> Option<(&'static str, &'static str)> {
    Some(match platform {
        "yandex_search" => (
            "direct",
            "https://yandex.ru/support/direct/ru/unified-performance-campaign/about",
        ),
        "yandex_rsya" => (
            "directVideo",
            "https://yandex.ru/support/direct/ru/efficiency/video",
        ),
        "vk_ads" => ("vkAds", "https://ads.vk.com/help"),
        "vk_clips" => ("vkClips", "https://vk.com/clips"),
        "vk" => ("vkPost", "https://vk.com/faq"),
        "vk_video" => ("vkVideo", "https://vk.com/faq"),
        "rutube_shorts" => ("rutube", "https://rutube.ru/info/shorts/"),
        "rutube" => ("rutube", "https://rutube.ru/info/upload/"),
        "instagram_reels" => (
            "reels",
            "https://srt.facebook.com/help/instagram/2720958398006062",
        ),
        "instagram" => ("instagram", "https://help.instagram.com/"),
        "tiktok" => (
            "tiktok",
            "https://support.tiktok.com/ru/using-tiktok/creating-videos/editing-posting-and-deleting",
        ),
        "youtube_shorts" => (
            "youtube",
            "https://support.google.com/youtube/answer/12779649",
        ),
        "youtube" => ("youtube", "https://support.google.com/youtube/answer/57407"),
        "telegram" => ("telegram", "https://telegram.org/faq/"),
        "dzen" => ("dzen", "https://dzen.ru/help/"),
        "max" => (
            "max",
            "https://business.max.ru/static/docs/MAX_b2b_toolkit.pdf",
        ),
        "tilda_blog" => ("tilda", "https://help-ru.tilda.cc/feeds"),
        _ => return None,
    })
}

/// Channels whose own service is chosen in Gate 0.
pub fn configured_channel(platform: &str) -> Option<&'static str> {
    Some(match platform {
        "pr" => "pr",
        "abandoned_cart" => "cart",
        "email" => "email",
        "loyalty" => "loyalty",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::{
        CreativeContent, CreativeMediaKind, LifecycleChoice, MaterialAudience, MaterialGoalSource,
        MaterialObjective, MaterialStageSuggestion, Uuid,
    };

    fn creative(description: &str) -> ApprovedCreative {
        ApprovedCreative {
            approved_at: "2026-12-01T09:00:00Z".parse().unwrap(),
            id: Uuid::nil(),
            stale: false,
            content: CreativeContent {
                headline: "Платье".into(),
                description: description.into(),
                call_to_action: "Записаться".into(),
                media_kind: CreativeMediaKind::Photo,
                media_url: "https://a.example/a.png".into(),
                landing_url: "https://a.example/".into(),
            },
        }
    }

    fn option(row: PlanRow, platform: &str) -> MaterialOption {
        MaterialOption {
            platform: platform.into(),
            row,
        }
    }

    #[test]
    fn a_video_opens_with_the_first_sentence() {
        let source = creative("Сошьём за три недели! Две примерки.");
        let post = from_creative(&source, &option(PlanRow::Carousel, "vk")).content;
        assert_eq!(post.headline, "Платье");
        assert_eq!(post.description, "Сошьём за три недели! Две примерки.");
        for of in [
            option(PlanRow::ShortVideo, "vk_clips"),
            option(PlanRow::PaidReach, "yandex_rsya"),
        ] {
            let video = from_creative(&source, &of).content;
            assert_eq!(video.headline, "Сошьём за три недели");
            assert_eq!(
                video.description,
                "Платье · Сошьём за три недели! Две примерки."
            );
        }
        // Without a first sentence the headline stays; long ones are cut.
        let video = option(PlanRow::Stories, "vk");
        assert_eq!(
            from_creative(&creative("\nТекст"), &video).content.headline,
            "Платье"
        );
        let long = from_creative(&creative(&"я".repeat(300)), &video);
        assert_eq!(long.content.headline.chars().count(), 200);
    }

    #[test]
    fn another_format_keeps_only_changed_texts() {
        let source = creative("Первая. Вторая.");
        let (post, video) = (
            option(PlanRow::Carousel, "vk"),
            option(PlanRow::ShortVideo, "vk_clips"),
        );
        let draft = from_creative(&source, &post);
        let next = with_option(&draft, &source, Some(&post), &video, false);
        assert_eq!(next.content.headline, "Первая");
        let kept = with_option(&draft, &source, Some(&post), &video, true);
        assert_eq!(kept.content.headline, "Платье");
        assert!(is_of(&video, &kept.content));
        let mut edited = draft.clone();
        edited.content.headline = "Своё".into();
        let next = with_option(&edited, &source, Some(&post), &video, false);
        assert_eq!(next.content.headline, "Своё");
        // A stage that was set and taken back counts as a change.
        let placed = Draft {
            placed: true,
            ..draft.clone()
        };
        let next = with_option(&placed, &source, Some(&post), &video, false);
        assert_eq!(next.content.headline, "Платье");
        // So does a format that is no longer offered.
        let next = with_option(&draft, &source, None, &video, false);
        assert_eq!(next.content.headline, "Платье");
    }

    #[test]
    fn an_event_brings_its_texts_and_a_possible_format() {
        let source = creative("Описание");
        let mut event = HistoricalMaterial {
            date: "2026-12-30".parse().unwrap(),
            details: String::new(),
            format: "Пост".into(),
            id: Uuid::nil(),
            options: vec![
                option(PlanRow::ShortVideo, "vk_clips"),
                option(PlanRow::Carousel, "vk"),
            ],
            revision: "2026-12-01T09:00:00Z".parse().unwrap(),
            title: "Показ".into(),
        };
        let post = from_creative(&source, &option(PlanRow::Carousel, "vk")).content;
        let draft = from_event(&source, &event, &post).unwrap().content;
        assert_eq!(
            (draft.headline.as_str(), draft.description.as_str()),
            ("Показ", "Описание")
        );
        assert!(is_of(&event.options[1], &draft));
        event.details = "Подробности".into();
        event.options.pop();
        let draft = from_event(&source, &event, &post).unwrap().content;
        assert_eq!(draft.description, "Подробности");
        assert!(is_of(&event.options[0], &draft));
        event.options.clear();
        assert_eq!(from_event(&source, &event, &post), None);
    }

    #[test]
    fn a_stage_is_recommended_for_a_known_context() {
        let (segment, job) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let choice = |id| LifecycleChoice {
            behavior: None,
            id,
            name: String::new(),
        };
        let mut options = MaterialContextOptions {
            goal: Some(MaterialGoalSource {
                metric: "orders".into(),
                target: "10".into(),
            }),
            jobs: vec![choice(job)],
            requires_job: false,
            segments: vec![choice(segment)],
            suggestions: vec![MaterialStageSuggestion {
                audience: MaterialAudience::NewAudience,
                objective: MaterialObjective::Learn,
                stage: MessageStage::Discover,
            }],
        };
        let mut context = MaterialContext {
            audience: Some(MaterialAudience::NewAudience),
            jtbd_id: None,
            objective: Some(MaterialObjective::Learn),
            segment_id: Some(segment),
        };
        let stage = Some(MessageStage::Discover);
        assert_eq!(recommended(&options, Some(&context)), stage);
        assert_eq!(recommended(&options, None), None);
        options.requires_job = true;
        assert_eq!(recommended(&options, Some(&context)), None);
        context.jtbd_id = Some(job);
        assert_eq!(recommended(&options, Some(&context)), stage);
        context.objective = None;
        assert_eq!(recommended(&options, Some(&context)), None);
        options.goal = None;
        context.objective = Some(MaterialObjective::Learn);
        assert_eq!(recommended(&options, Some(&context)), None);
    }
}
