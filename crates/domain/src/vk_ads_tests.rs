//! Unit tests of `vk_ads`, named after the sections of docs/domain/02-gates-3-5.md «Таргет · VK Реклама ·
//! Продукт/Услуга (live 2.3.526)».

use super::*;

fn o(id: &str, v: &str) -> SourceOption {
    SourceOption {
        id: id.into(),
        value: v.into(),
        role: None,
    }
}

fn sources() -> Sources {
    Sources {
        segments: vec![o("seg", "Семьи с детьми")],
        jtbd: vec![o("j1", "Когда…")],
        positioning: vec![o("positioning", "Пицца у дома")],
        positioning_inherited: true,
        usp: vec![],
        offers: vec![o("off", "Скидка 10%")],
        cta: vec![SourceOption {
            id: "off::primary".into(),
            value: "Заказать".into(),
            role: Some(CtaRole::Primary),
        }],
    }
}

fn ready_card(id: &str) -> Creative {
    Creative {
        id: id.into(),
        format: "image".into(),
        text: "Горячая пицца".into(),
        headline: "Маргарита".into(),
        asset: "https://cdn.ru/a.png".into(),
        budget: "1000".into(),
        status: Status::Ready,
        ..Creative::default()
    }
}

/// A workspace with every stage before «Запуск» ready.
fn full() -> Workspace {
    let mut w = Workspace::default();
    for (f, v) in [
        (Field::CampaignGoal, "Заявки"),
        (Field::LandingUrl, "https://pizza.ru/margarita"),
        (Field::Geography, "Москва"),
        (Field::Age, "25-45"),
        (Field::Gender, "any"),
        (Field::PlacementMode, "auto"),
        (Field::Placements, "Лента"),
        (Field::Budget, "5000"),
        (Field::PeriodStart, "2026-12-07"),
        (Field::PeriodEnd, "2026-12-13"),
        (Field::BiddingStrategy, "Наименьшая цена"),
        (Field::Optimization, "Лиды"),
        (Field::Labeling, "erid"),
        (Field::PolicyChecked, "true"),
        (Field::RequiredChecked, "true"),
        (Field::ModerationStatus, "approved"),
    ] {
        w.fields.insert(f, v.into());
    }
    w.creatives.push(ready_card("c1"));
    w
}

fn up() -> Upstream {
    upstream("Маргарита", "", "Заказать", &TargetValues::default())
}

#[test]
fn inheritance_first_source_wins() {
    // docs «Наследование значений».
    let card = TargetValues {
        objective: "Охват".into(),
        gender: "female".into(),
        budget: "1,5".into(),
        search_queries: "пицца".into(),
        site_visitors: "посетители".into(),
        ..TargetValues::default()
    };
    let u = upstream(" Маргарита ", "https://p.ru", "Заказать", &card);
    assert_eq!(u.values[&Field::PromotionObject], "Маргарита");
    assert_eq!(u.origins[&Field::LandingUrl], Origin::ProductUrl);
    assert_eq!(u.values[&Field::TargetAction], "Заказать");
    assert_eq!(u.values[&Field::CampaignGoal], "Охват");
    assert_eq!(u.origins[&Field::CampaignGoal], Origin::Campaign);
    assert_eq!(u.values[&Field::Gender], "female");
    assert_eq!(u.values[&Field::Budget], "1,5");
    assert_eq!(u.values[&Field::KeyPhrases], "пицца");
    assert_eq!(u.values[&Field::Retargeting], "посетители");
    let u = upstream(
        "",
        "",
        "",
        &TargetValues {
            gender: "Все / мужчины".into(),
            budget: "10 000 ₽".into(),
            ..TargetValues::default()
        },
    );
    assert!(!u.values.contains_key(&Field::Gender));
    assert!(!u.values.contains_key(&Field::Budget));
    assert_eq!(gender_choice("Мужской"), Some("male"));
    assert_eq!(gender_choice("ANY"), Some("any"));
}

#[test]
fn effective_values_defaults() {
    // docs «Действующие значения»: typed over inherited, first Gate 0 record, the only card, its format.
    let s = sources();
    let mut w = Workspace::default();
    w.fields.insert(Field::PromotionObject, "Своя".into());
    w.creatives.push(ready_card("c1"));
    let e = effective(&w, &s, &up());
    assert_eq!(e.get(Field::PromotionObject), "Своя");
    assert!(!e.origins.contains_key(&Field::PromotionObject));
    assert_eq!(e.get(Field::SegmentRef), "seg");
    assert_eq!(e.origins[&Field::SegmentRef], Origin::SourceProduct);
    assert_eq!(e.origins[&Field::PositioningRef], Origin::SourceProject);
    assert_eq!(e.get(Field::UspRef), "");
    assert_eq!(e.get(Field::CreativeCardId), "c1");
    assert_eq!(e.origins[&Field::CreativeCardId], Origin::OnlyCreative);
    assert_eq!(e.get(Field::AdFormat), "image");
    assert_eq!(e.origins[&Field::AdFormat], Origin::SelectedCreative);
    assert_eq!(e.origins[&Field::TargetAction], Origin::ProductCta);
    w.creatives.push(ready_card("c2"));
    let e = effective(&w, &s, &up());
    assert_eq!(e.get(Field::CreativeCardId), "");
    assert_eq!(e.get(Field::AdFormat), "");
}

#[test]
fn value_checks() {
    // docs «Проверка значения».
    let mut e = Effective::default();
    assert!(!value_valid(Field::Budget, "0", &e));
    assert!(!value_valid(Field::Budget, "1,5", &e));
    assert!(value_valid(Field::Budget, " 12.5 ", &e));
    assert!(value_valid(Field::LandingUrl, "HTTPS://pizza.ru/x", &e));
    assert!(!value_valid(Field::LandingUrl, "https://pizza", &e));
    assert!(!value_valid(Field::LandingUrl, "https://.ru", &e));
    assert!(!value_valid(Field::LandingUrl, "pizza.ru", &e));
    assert!(!value_valid(Field::PolicyChecked, "", &e));
    assert!(value_valid(Field::PolicyChecked, "true", &e));
    e.values.insert(Field::PeriodStart, "2026-12-10".into());
    assert!(!value_valid(Field::PeriodEnd, "2026-12-09", &e));
    assert!(value_valid(Field::PeriodEnd, "2026-12-10", &e));
    assert!(!value_valid(Field::Geography, "  ", &e));
}

#[test]
fn creative_readiness() {
    // docs «Готовность креатива».
    let mut e = Effective::default();
    let mut c = ready_card("c");
    assert!(!creative_valid(&c, &e), "no address");
    e.values
        .insert(Field::LandingUrl, "https://pizza.ru".into());
    assert!(creative_valid(&c, &e));
    c.status = Status::InProgress;
    assert!(!creative_valid(&c, &e));
    c.status = Status::Launched;
    assert!(creative_valid(&c, &e));
    c.budget = "0".into();
    assert!(!creative_valid(&c, &e));
    c.budget = "10".into();
    c.destination = "ftp://x.ru".into();
    assert!(!creative_valid(&c, &e));
    c.destination = String::new();
    c.format = "reels".into();
    assert!(!creative_valid(&c, &e));
}

#[test]
fn stage_statuses() {
    // docs «Статус этапа».
    let s = sources();
    let empty = Workspace::default();
    let m = Model::new(&empty, &s, &up());
    // The product name and its CTA are inherited: «В работе».
    assert_eq!(m.stage_status(Stage::Goal), Status::InProgress);
    // The first Gate 0 segment is picked: «В работе».
    assert_eq!(m.stage_status(Stage::Audience), Status::InProgress);
    assert_eq!(m.stage_status(Stage::Placements), Status::NotStarted);
    assert_eq!(m.stage_status(Stage::Launch), Status::NotStarted);
    assert_eq!(m.stage_status(Stage::Analytics), Status::NotStarted);
    assert_eq!(m.ready_stages(), 0);
    let none = Sources::default();
    let m = Model::new(
        &empty,
        &none,
        &upstream("", "", "", &TargetValues::default()),
    );
    assert_eq!(m.stage_status(Stage::Goal), Status::NotStarted);
    assert_eq!(m.stage_status(Stage::Creative), Status::NotStarted);

    let mut w = full();
    let m = Model::new(&w, &s, &up());
    for stage in &Stage::ALL[..7] {
        assert_eq!(m.stage_status(*stage), Status::Ready, "{stage:?}");
    }
    assert!(m.can_ready());
    assert_eq!(m.ready_stages(), 7);
    assert_eq!(m.platform_status(), PlatformStatus::Ready);

    w.fields
        .insert(Field::ModerationStatus, "on_moderation".into());
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Review), Status::OnModeration);
    assert!(!m.can_ready());
    w.fields.insert(Field::ModerationStatus, "rejected".into());
    w.fields.insert(Field::LaunchStatus, "ready".into());
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Review), Status::Rejected);
    assert_eq!(m.stage_status(Stage::Launch), Status::NeedsAttention);
    w.overrides.insert(Stage::Review, Override::NotRequired);
    w.overrides.insert(Stage::Launch, Override::Problem);
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Review), Status::NotRequired);
    // «Не требуется» is not «Готово»: the launch still needs attention; «Запуск» has no override.
    assert_eq!(m.stage_status(Stage::Launch), Status::NeedsAttention);

    let mut w = full();
    w.fields.insert(Field::LaunchStatus, "launched".into());
    w.fields.insert(Field::LaunchDate, "2026-12-07".into());
    w.fields.insert(Field::Impressions, "1000".into());
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Launch), Status::Launched);
    assert_eq!(m.stage_status(Stage::Analytics), Status::InProgress);
    w.fields.insert(Field::Spend, "500".into());
    w.fields.insert(Field::Conclusion, "Норма".into());
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Analytics), Status::Ready);
    assert_eq!(m.ready_stages(), 9);

    // A creative card that is not ready keeps «Креатив и оффер» in work.
    let mut w = full();
    w.creatives[0].status = Status::InProgress;
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Creative), Status::InProgress);
    // A segment that is gone is marked and keeps the stage in work.
    let mut w = full();
    w.fields.insert(Field::SegmentRef, "gone".into());
    let m = Model::new(&w, &s, &up());
    assert_eq!(m.stage_status(Stage::Audience), Status::InProgress);
    assert!(m.invalid(Field::SegmentRef.def()));
    assert!(!m.invalid(Field::Geography.def()));
}

#[test]
fn formats_and_plan_fact() {
    // docs «Форматы и план», «План / факт».
    assert_eq!(format_status(0, 0, 0), Status::NotStarted);
    assert_eq!(format_status(0, 1, 0), Status::InProgress);
    assert_eq!(format_status(2, 1, 1), Status::InProgress);
    assert_eq!(format_status(2, 3, 2), Status::Ready);
    let s = sources();
    let mut w = full();
    w.plans.insert("image".into(), 2);
    w.plans.insert("carousel".into(), 1);
    w.creatives[0].spend = "1500".into();
    w.creatives[0].result = "12 заявок".into();
    w.creatives[0].creative_angle = "Вкус".into();
    w.creatives.push(Creative {
        id: "c2".into(),
        format: "image".into(),
        spend: "250.5".into(),
        ..Creative::default()
    });
    let m = Model::new(&w, &s, &up());
    let rows = m.format_rows();
    assert_eq!(rows.len(), 5);
    let image = &rows[1];
    assert_eq!((image.plan, image.completed), (2, 1));
    assert_eq!(image.status, Status::InProgress);
    assert_eq!(image.angles, "Вкус");
    assert_eq!(rows[0].status, Status::NotStarted);
    assert_eq!(rows[2].status, Status::InProgress);
    let f = m.facts();
    assert_eq!((f.planned, f.ready, f.launched), (3, 1, 0));
    assert!((f.spent - 1750.5).abs() < 1e-9);
    assert_eq!(f.result, "12 заявок");
    // No cards: «Потрачено» is a plain zero (not -0).
    let empty = Workspace::default();
    let spent = Model::new(&empty, &s, &up()).facts().spent;
    assert!(spent == 0.0 && spent.is_sign_positive());
}

#[test]
fn analytics_ratios() {
    // docs «Аналитика и оптимизация»: CTR and CPL / CPA.
    let mut w = Workspace::default();
    assert_eq!(ctr(&w), None);
    w.fields.insert(Field::Impressions, "2000".into());
    w.fields.insert(Field::Clicks, "50".into());
    assert_eq!(ctr(&w), Some(2.5));
    w.fields.insert(Field::Spend, "1000".into());
    assert_eq!(cpl(&w), None);
    w.fields.insert(Field::Leads, "4".into());
    assert_eq!(cpl(&w), Some(250.0));
    w.fields.insert(Field::Leads, "0".into());
    assert_eq!(cpl(&w), None);
}

#[test]
fn vk_row_status() {
    // docs «Статус строки VK Реклама».
    use BlockStatus as B;
    assert_eq!(
        row_status(PlatformStatus::Idle, B::NotStarted),
        B::NotStarted
    );
    assert_eq!(
        row_status(PlatformStatus::Idle, B::NotRequired),
        B::NotStarted
    );
    assert_eq!(row_status(PlatformStatus::Idle, B::Ready), B::InProgress);
    assert_eq!(
        row_status(PlatformStatus::Active, B::NotStarted),
        B::InProgress
    );
    assert_eq!(row_status(PlatformStatus::Ready, B::NotStarted), B::Ready);
    let s = sources();
    let mut w = Workspace::default();
    w.plans.insert("image".into(), 1);
    assert_eq!(
        Model::new(&w, &s, &up()).platform_status(),
        PlatformStatus::Idle
    );
    w.fields.insert(Field::PolicyChecked, String::new());
    assert_eq!(
        Model::new(&w, &s, &up()).platform_status(),
        PlatformStatus::Idle
    );
    w.fields.insert(Field::Age, "18+".into());
    assert_eq!(
        Model::new(&w, &s, &up()).platform_status(),
        PlatformStatus::Active
    );
}

#[test]
fn edits_and_launch() {
    // docs «Изменение значения», «Карточка креатива».
    let s = sources();
    let w = Workspace::default();
    let m = Model::new(&w, &s, &up());
    assert_eq!(normalize(&m, Field::Gender, "male"), Ok("male".into()));
    assert_eq!(
        normalize(&m, Field::Gender, "Мужской"),
        Err(EditError::Invalid)
    );
    assert_eq!(normalize(&m, Field::SegmentRef, "seg"), Ok("seg".into()));
    assert_eq!(
        normalize(&m, Field::SegmentRef, "x"),
        Err(EditError::UnknownSource)
    );
    assert_eq!(normalize(&m, Field::SegmentRef, ""), Ok(String::new()));
    assert_eq!(
        normalize(&m, Field::CreativeCardId, "c1"),
        Err(EditError::UnknownCreative)
    );
    assert_eq!(normalize(&m, Field::Budget, "abc"), Err(EditError::Invalid));
    assert_eq!(
        normalize(&m, Field::PeriodStart, "2026-13-01"),
        Err(EditError::Invalid)
    );
    assert_eq!(
        normalize(&m, Field::PolicyChecked, "yes"),
        Err(EditError::Invalid)
    );
    assert_eq!(
        normalize(&m, Field::LaunchStatus, "ready"),
        Err(EditError::NotReady)
    );
    assert_eq!(
        normalize(&m, Field::LaunchStatus, "paused"),
        Ok("paused".into())
    );
    assert_eq!(
        normalize(&m, Field::Conclusion, &"x".repeat(TEXT_MAX + 1)),
        Err(EditError::TooLong)
    );

    let mut w = full();
    let m = Model::new(&w, &s, &up());
    assert_eq!(
        normalize(&m, Field::LaunchStatus, "ready"),
        Ok("ready".into())
    );
    assert_eq!(
        normalize(&m, Field::LaunchStatus, "launched"),
        Err(EditError::NoLaunchDate)
    );
    let card = Creative {
        id: "c9".into(),
        ..Creative::default()
    };
    assert_eq!(
        normalize_creative(&m, &card, CreativeField::Status, "ready"),
        Err(EditError::CreativeNotReady)
    );
    assert_eq!(
        normalize_creative(&m, &w.creatives[0], CreativeField::Status, "launched"),
        Err(EditError::CreativeNotReady)
    );
    assert_eq!(
        normalize_creative(&m, &card, CreativeField::CtaRef, "off::primary"),
        Ok("off::primary".into())
    );
    assert_eq!(
        normalize_creative(&m, &card, CreativeField::Format, "reels"),
        Err(EditError::Invalid)
    );
    w.fields.insert(Field::LaunchDate, "2026-12-07".into());
    w.fields.insert(Field::LaunchStatus, "launched".into());
    let m = Model::new(&w, &s, &up());
    assert_eq!(
        normalize(&m, Field::LaunchStatus, "launched"),
        Ok("launched".into())
    );
    assert_eq!(
        normalize_creative(&m, &w.creatives[0], CreativeField::Status, "launched"),
        Ok("launched".into())
    );
    w.fields.insert(Field::CampaignGoal, "Заявки".into());
    let c = new_creative(&w, "n".into()).unwrap();
    assert_eq!(
        (c.campaign_goal.as_str(), c.status),
        ("Заявки", Status::NotStarted)
    );
}

#[test]
fn target_card_status() {
    // docs «Таргет · VK Реклама · Продукт/Услуга» · «Статус карточки»: the creative alone starts the card.
    let c = master::Campaign::default();
    assert_eq!(target_status(&c, "", ""), BlockStatus::NotStarted);
    assert_eq!(target_status(&c, "", "баннер"), BlockStatus::InProgress);
    let hold = master::Campaign {
        decision: Some(Decision::Hold),
        ..master::Campaign::default()
    };
    assert_eq!(target_status(&hold, "", "баннер"), BlockStatus::NotRequired);
    assert_eq!(TargetField::Decision.normalize("x"), None);
    assert_eq!(TargetField::Notes.normalize("ok").as_deref(), Some("ok"));
    assert_eq!(default_objective("", ""), None);
}
