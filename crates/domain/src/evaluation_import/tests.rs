use super::*;
use proptest::prelude::*;

fn rows(lines: &[&[&str]]) -> Vec<Vec<String>> {
    lines
        .iter()
        .map(|l| l.iter().map(|c| (*c).to_owned()).collect())
        .collect()
}

fn sheet(lines: &[&[&str]]) -> Vec<Sheet> {
    vec![Sheet {
        name: "Лист1".into(),
        rows: rows(lines),
    }]
}

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

/// A Direct «Поиск · Эффективность» XLSX as the template exports it.
pub(crate) fn direct_search() -> Vec<Sheet> {
    sheet(&[
        &["Отчёт: Статистика по кампании · Размещение в поиске"],
        &["Клиент: ООО Кофейня (coffee-shop)"],
        &["Период: 01.11.2026 - 14.11.2026"],
        &["Часовой пояс: Europe/Moscow"],
        &["Атрибуция: Последний значимый переход"],
        &["Цель: Заявка"],
        &["НДС: без НДС"],
        &["Фильтры отчёта: Тип площадки = Поиск"],
        &[
            "№ Кампании",
            "Кампания",
            "№ Группы",
            "№ Объявления",
            "Тип площадки",
            "Показы",
            "Клики",
            "CTR, %",
            "Расход, ₽",
            "Конверсии",
            "CPA",
        ],
        &[
            "7123456",
            "Кофе зерно",
            "551",
            "9001",
            "Поиск",
            "1 200",
            "60",
            "5",
            "3 000,50",
            "3",
            "1000,17",
        ],
        &[
            "7123456",
            "Кофе зерно",
            "552",
            "9002",
            "Поиск",
            "800",
            "20",
            "2,5",
            "1500",
            "0",
            "-",
        ],
        &[
            "Итого",
            "",
            "",
            "",
            "",
            "2000",
            "80",
            "4",
            "4500,50",
            "3",
            "",
        ],
    ])
}

/// docs/domain/02-gates-3-5.md «Import pipeline» · header detection: the alias table ignores case, ё, quotes,
/// a trailing currency and punctuation.
#[test]
fn import_pipeline_header_aliases() {
    assert_eq!(header_key("Расход (руб.)"), "расход");
    assert_eq!(header_key("«Расход, ₽»"), "расход");
    assert_eq!(header_key("  ID   Кампании "), "id кампании");
    assert_eq!(header_key("Ср. позиция"), "ср позиция");
    let c = columns(&rows(&[&["Дата", "№ Кампании", "Показы", "Клики", "Расход, руб."]])[0]);
    assert_eq!(c.get(Col::Date), Some(0));
    assert_eq!(c.get(Col::CampaignId), Some(1));
    assert_eq!(c.get(Col::Metric(Metric::Spend)), Some(4));
    // A single conversion-like column counts as conversions; two make the definition ambiguous.
    let one = columns(&rows(&[&["Страница", "Визиты", "Конверсия по цели «Заявка»"]])[0]);
    assert_eq!(one.get(Col::Metric(Metric::Conversions)), Some(2));
    assert!(!one.ambiguous_conversions);
    let two = columns(
        &rows(&[&[
            "Страница",
            "Достижения: конверсии А",
            "Конверсии Б",
            "Конверсия, %",
        ]])[0],
    );
    assert!(two.ambiguous_conversions);
}

/// «Import pipeline» · numbers: blank and dashes are unknown, never zero; negatives are refused.
#[test]
fn import_pipeline_numbers_and_dates() {
    assert_eq!(number("1 234,50 ₽"), Ok(Some(dec("1234.5"))));
    assert_eq!(number("12%"), Ok(Some(dec("12"))));
    assert_eq!(number("—"), Ok(None));
    assert_eq!(number(""), Ok(None));
    assert_eq!(number("0"), Ok(Some(Decimal::ZERO)));
    assert_eq!(number("-5"), Err(RowProblem::Negative));
    assert!(matches!(number("abc"), Err(RowProblem::NotNumber { .. })));
    assert_eq!(signed("-12,5"), Ok(Some(dec("-12.5"))));
    assert_eq!(date("05.11.2026"), NaiveDate::from_ymd_opt(2026, 11, 5));
    assert_eq!(
        date("2026-11-05 00:00"),
        NaiveDate::from_ymd_opt(2026, 11, 5)
    );
    assert_eq!(date("31.02.2026"), None);
}

/// «Import pipeline» · Direct preamble: login, period, currency, time zone, attribution, goal, VAT and coverage;
/// a query-free Search placement report is `yandex_search`; the «Итого» row is kept apart.
#[test]
fn import_pipeline_direct_preamble() {
    let r = parse("search.xlsx", &direct_search()).unwrap();
    let d = r.direct.as_ref().unwrap();
    assert_eq!(d.login, "coffee-shop");
    assert_eq!(d.currency, "RUB");
    assert_eq!(d.tool, Some(Tool::YandexSearch));
    assert_eq!(d.kind, DirectKind::Search);
    assert_eq!(d.header_row, 9);
    assert_eq!(d.totals.len(), 1);
    assert_eq!(d.totals[0].metric(Metric::Spend), Some(dec("4500.5")));
    assert_eq!(r.report_type, ReportType::Perf);
    assert_eq!(r.meta.account_id, "coffee-shop");
    assert_eq!(r.meta.time_zone, "Europe/Moscow");
    assert_eq!(r.meta.attribution, "Последний значимый переход");
    assert_eq!(r.meta.conversion_definition, "Заявка");
    assert_eq!(r.meta.vat, "без НДС");
    assert_eq!(r.meta.coverage, "Тип площадки = Поиск");
    assert_eq!(r.meta.period_start, NaiveDate::from_ymd_opt(2026, 11, 1));
    assert_eq!(r.meta.period_end, NaiveDate::from_ymd_opt(2026, 11, 14));
    assert_eq!(r.records.len(), 2);
    assert_eq!(r.records[0].metric(Metric::Impressions), Some(dec("1200")));
    assert_eq!(r.records[0].metric(Metric::DirectCpa), Some(dec("1000.17")));
    assert_eq!(r.records[1].metric(Metric::DirectCpa), None);
    assert_eq!(r.evidence.detected_platform, Some(Platform::Yandex));
    assert!(r.errors.is_empty());
    assert_eq!(r.entity_ids(), ["7123456"]);
    assert!(d.dimensions.contains(&"Тип площадки".to_owned()));
}

/// «Import pipeline»: Direct-attributed revenue and orders are not payment evidence.
#[test]
fn import_pipeline_direct_revenue_is_not_payment_evidence() {
    let r = parse(
        "rsya.csv",
        &sheet(&[
            &["Отчёт: Площадки РСЯ"],
            &["Клиент: Кофейня (coffee)"],
            &[
                "№ Кампании",
                "Площадка",
                "Показы",
                "Клики",
                "Расход, ₽",
                "Доход",
                "Заказы",
                "ROI",
            ],
            &[
                "8000001",
                "news.example",
                "1000",
                "10",
                "200",
                "5000",
                "2",
                "-0,4",
            ],
        ]),
    )
    .unwrap();
    assert_eq!(r.report_type, ReportType::Placement);
    let row = &r.records[0];
    assert_eq!(row.metric(Metric::ActualRevenue), None);
    assert_eq!(row.metric(Metric::Orders), None);
    assert_eq!(row.metric(Metric::DirectRevenue), Some(dec("5000")));
    assert_eq!(row.metric(Metric::DirectRoi), Some(dec("-0.4")));
    assert_eq!(r.direct.as_ref().unwrap().tool, Some(Tool::YandexRsya));
}

/// «Import pipeline»: a generic Metrika CSV; tool from the preamble; rows outside the table are not metrics.
#[test]
fn import_pipeline_generic_metrika_and_business() {
    let r = parse(
        "metrika.csv",
        &sheet(&[
            &["Яндекс Метрика · Посещаемость"],
            &["Страница", "Дата", "Визиты", "Конверсия по цели «Заявка»"],
            &["https://coffee.test/", "01.11.2026", "120", "4"],
            &["https://coffee.test/", "02.11.2026", "100", ""],
            &["Итого", "", "220", "4"],
        ]),
    )
    .unwrap();
    assert_eq!(r.meta.tool, Some(Tool::YandexMetrika));
    assert_eq!(
        r.evidence.detected_tool,
        Some(Detected::Tool(Tool::YandexMetrika))
    );
    assert_eq!(r.report_type, ReportType::Perf);
    assert_eq!(r.records.len(), 2);
    assert_eq!(r.meta.conversion_definition, "Конверсия по цели «Заявка»");
    assert_eq!(r.meta.period_start, NaiveDate::from_ymd_opt(2026, 11, 1));
    assert_eq!(r.meta.period_end, NaiveDate::from_ymd_opt(2026, 11, 2));

    let b = parse(
        "crm.csv",
        &sheet(&[
            &[
                "ID кампании",
                "Лиды",
                "Оплаченные заказы",
                "Выручка",
                "Маржа",
            ],
            &["7123456", "3", "2", "9000", "40"],
        ]),
    )
    .unwrap();
    assert_eq!(b.report_type, ReportType::Business);
    assert_eq!(b.meta.sales_definition, SalesDefinition::PaidSales);
    assert_eq!(b.meta.conversion_kind, Some(ConversionKind::Lead));
}

/// «Import pipeline» · file reading: several metric sheets, no headers, bad cells.
#[test]
fn import_pipeline_file_errors() {
    let two = vec![
        Sheet {
            name: "A".into(),
            rows: rows(&[&["Показы"], &["1"]]),
        },
        Sheet {
            name: "B".into(),
            rows: rows(&[&["Клики"], &["1"]]),
        },
    ];
    assert_eq!(parse("x.xlsx", &two), Err(ParseError::MultipleSheets));
    assert_eq!(
        parse("x.csv", &sheet(&[&["Имя", "Город"], &["a", "b"]])),
        Err(ParseError::NoHeaders)
    );
    assert_eq!(
        parse("x.csv", &sheet(&[&["Показы", "Клики"], &["", ""]])),
        Err(ParseError::NoMetrics)
    );
    let r = parse(
        "x.csv",
        &sheet(&[
            &["Дата", "ID кампании", "Показы", "Маржа", "Валюта"],
            &["99.99.2026", "1", "10", "", "RUB"],
            &["01.11.2026", "1", "-3", "", "USD"],
            &["01.11.2026", "1", "5", "120", "RUB"],
        ]),
    )
    .unwrap();
    assert_eq!(
        r.errors,
        [
            ParseIssue::Row {
                row: 2,
                problem: RowProblem::BadDate
            },
            ParseIssue::Row {
                row: 3,
                problem: RowProblem::Negative
            },
            ParseIssue::Row {
                row: 4,
                problem: RowProblem::MarginOver100
            },
            ParseIssue::MultipleValues {
                field: "currency".into()
            },
        ]
    );
}

/// «Nine blocks» 1 · Direct structure XLSX: the «Тексты» sheet with the campaign id in its metadata.
#[test]
fn nine_blocks_setup_structure_texts_sheet() {
    let texts = rows(&[
        &["Тип кампании:", "Текстово-графические объявления"],
        &["№ заказа:", "7123456"],
        &["Валюта:", "RUB"],
        &[
            "Название кампании",
            "ID группы",
            "Название группы",
            "ID фразы",
            "Фраза (с минус-словами)",
            "ID объявления",
            "Заголовок 1",
            "Текст",
            "Ссылка",
            "Регион",
        ],
        &[
            "Кофе зерно",
            "551",
            "Арабика",
            "1",
            "купить кофе -бесплатно",
            "9001",
            "Кофе",
            "Свежая обжарка",
            "https://coffee.test/",
            "213",
        ],
        &[
            "Кофе зерно",
            "551",
            "Арабика",
            "2",
            "кофе в зёрнах",
            "9001",
            "Кофе",
            "Свежая обжарка",
            "https://coffee.test/",
            "213",
        ],
        &[
            "Кофе зерно",
            "552",
            "Робуста",
            "3",
            "робуста",
            "9002",
            "Робуста",
            "Крепко",
            "https://coffee.test/r",
            "213",
        ],
    ]);
    let regions = rows(&[&["ID", "Регион"], &["213", "Москва"]]);
    let sheets = vec![
        Sheet {
            name: "Тексты".into(),
            rows: texts,
        },
        Sheet {
            name: "Регионы".into(),
            rows: regions,
        },
    ];
    let Upload::Structure(s) = read("campaign.xlsx", &sheets).unwrap() else {
        panic!("structure")
    };
    assert_eq!(s.campaign.id, "7123456");
    assert_eq!(s.campaign.name, "Кофе зерно");
    assert_eq!(s.campaign.campaign_type, "Текстово-графические объявления");
    assert_eq!(
        (
            s.counts.groups,
            s.counts.ads,
            s.counts.phrases,
            s.counts.landings,
            s.counts.regions
        ),
        (2, 2, 3, 2, 1)
    );
    assert_eq!(s.records[0].region, "Москва");
    assert_eq!(s.records[0].phrase, "купить кофе -бесплатно");

    let technical = vec![Sheet {
        name: "Тексты".into(),
        rows: rows(&[&["№ заказа:", "12"], &["ID группы", "Фраза"], &["1", "a"]]),
    }];
    assert_eq!(
        read("x.xlsx", &technical),
        Err(ParseError::StructureTechnicalId { value: "12".into() })
    );
}

#[test]
fn import_pipeline_tool_detection() {
    let t = |s: &str| detect_tool(s);
    assert_eq!(
        t("Яндекс Директ РСЯ"),
        Some(Detected::Tool(Tool::YandexRsya))
    );
    assert_eq!(t("Яндекс Директ"), Some(Detected::DirectFamily));
    assert_eq!(
        t("yandex direct search"),
        Some(Detected::Tool(Tool::YandexSearch))
    );
    assert_eq!(t("Google Ads"), None);
    assert_eq!(
        t("Google Ads Search"),
        Some(Detected::Tool(Tool::GoogleSearch))
    );
    assert_eq!(t("VK Реклама"), Some(Detected::Tool(Tool::VkAds)));
    assert_eq!(t("Telegram Ads"), Some(Detected::Tool(Tool::TelegramAds)));
    assert_eq!(t("Unisender email"), Some(Detected::Tool(Tool::Email)));
    assert_eq!(t("vk_content"), Some(Detected::Tool(Tool::VkContent)));
    assert_eq!(platform_evidence("Meta Ads"), Some(Platform::Meta));
}

proptest! {
    /// «Import pipeline» · header detection: the table header is found below any number (< 40) of free-text lines
    /// without metric words, whatever its case, ё and a currency suffix.
    #[test]
    fn import_pipeline_header_detection_finds_the_table(
        lead in 0usize..30,
        upper in any::<bool>(),
        rub in any::<bool>(),
        filler in "[a-zа-я ]{0,12}",
    ) {
        let mut lines: Vec<Vec<String>> = (0..lead).map(|i| vec![format!("{filler}{i}")]).collect();
        let spend = if rub { "Расход (руб.)" } else { "Расход" };
        let header: Vec<String> = ["ID кампании", "Показы", spend]
            .iter()
            .map(|h| if upper { h.to_uppercase() } else { (*h).to_owned() })
            .collect();
        lines.push(header);
        lines.push(vec!["1".into(), "10".into(), "5".into()]);
        prop_assert_eq!(header_index(&lines), Some(lead));
        let r = parse("p.csv", &[Sheet { name: "s".into(), rows: lines }]).unwrap();
        prop_assert_eq!(r.records.len(), 1);
        prop_assert_eq!(r.records[0].metric(Metric::Spend), Some(Decimal::from(5)));
    }

    /// Any decimal written with spaces, a comma and ₽ reads back as the same value.
    #[test]
    fn import_pipeline_numbers_roundtrip(int in 0u64..10_000_000, frac in 0u32..100) {
        let text = format!("{} {:03},{:02} ₽", int / 1000, int % 1000, frac);
        let expected = Decimal::from(int) + Decimal::new(i64::from(frac), 2);
        prop_assert_eq!(number(&text), Ok(Some(expected.normalize())));
    }
}
