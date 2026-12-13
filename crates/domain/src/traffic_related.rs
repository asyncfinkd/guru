//! Gate 2 «Связанные настройки»: the retired legacy cards a company block replaced or relies on, shown under the
//! block (docs/domain/01-gates-0-2.md «Gate 2 · Связанные настройки»; legacy `g2s4MoveLegacyCards`,
//! `gate0-marketing-source-links.js`). Read-only: a row is a title, a status and a link to its source.

use serde::Serialize;
use std::collections::BTreeSet;

use crate::gate::GateSlug;
use crate::marketing::{InfraRow, ToolStatus};
use crate::marketing_view::tool_key;
use crate::traffic_services::ServiceStatus;

/// Where a row's «← Открыть источник в Gate N · …» leads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub gate: GateSlug,
    /// The source's name after «Gate N · » (a Gate 0 infrastructure row or a card title).
    pub label: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Related {
    /// The retired card's title (shown with « · Компания»).
    pub title: &'static str,
    /// «Заменено блоком «…»».
    pub replaced_by: Option<&'static str>,
    pub source: Option<Source>,
    /// The status follows this Gate 0 infrastructure row (legacy `g0MarketingDerivedStatus`); otherwise the
    /// retired card's own status, which is not migrated: «Не начато».
    pub infra: Option<&'static str>,
}

const fn gate0(label: &'static str) -> Option<Source> {
    Some(Source {
        gate: GateSlug::StartingPoint,
        label,
    })
}

const fn row(title: &'static str) -> Related {
    Related {
        title,
        replaced_by: None,
        source: None,
        infra: None,
    }
}

const fn cabinet(title: &'static str, infra: &'static str) -> Related {
    Related {
        title,
        replaced_by: None,
        source: gate0(infra),
        infra: Some(infra),
    }
}

const fn crm(title: &'static str) -> Related {
    Related {
        title,
        replaced_by: Some("Приём заявок"),
        source: gate0("CRM"),
        infra: None,
    }
}

const STATUSES_TO_ANALYTICS: Source = Source {
    gate: GateSlug::Implementation,
    label: "Передача лидов и статусов не теряется",
};

/// The rows under a block, in live order (live 2.3.526 with an empty project).
pub fn related(block: &str) -> &'static [Related] {
    match block {
        "company-domain" => {
            const {
                &[Related {
                    replaced_by: Some("Домен и HTTPS"),
                    ..row("Домен")
                }]
            }
        }
        "company-yandex-business" => {
            const {
                &[
                    row("Яндекс Бизнес, карточка компании"),
                    row("Яндекс Бизнес, отзывы"),
                ]
            }
        }
        "company-telegram-ads" => {
            const { &[cabinet("Telegram Ads · рекламный кабинет", "Telegram Ads")] }
        }
        "company-meta-ads" => {
            const { &[cabinet("Meta Ads · рекламный кабинет", "Meta Ads")] }
        }
        "company-ga4" => const { &[cabinet("Google Analytics 4", "Google Analytics 4")] },
        "company-gsc" => const { &[cabinet("Google Search Console", "Google Search Console")] },
        "company-google-ads" => {
            const { &[cabinet("Google Ads · рекламный кабинет", "Google Ads")] }
        }
        "company-leads" => {
            const {
                &[
                    crm("CRM, карточка лида"),
                    crm("CRM, воронка / статусы"),
                    crm("CRM, источник лида"),
                    crm("Интеграция сайта с CRM"),
                    Related {
                        source: gate0("Уведомления о заявках"),
                        ..row("Email-уведомления")
                    },
                    Related {
                        source: gate0("Уведомления о заявках"),
                        ..row("Telegram / WhatsApp-уведомления")
                    },
                    Related {
                        source: gate0("Коллтрекинг"),
                        ..row("Коллтрекинг")
                    },
                    Related {
                        source: Some(STATUSES_TO_ANALYTICS),
                        ..row("Передача статусов из CRM в аналитику")
                    },
                ]
            }
        }
        "company-safety" => {
            const {
                &[
                    Related {
                        replaced_by: Some("Юридическая защита"),
                        source: gate0("Политика конфиденциальности"),
                        ..row("Политика конфиденциальности")
                    },
                    Related {
                        replaced_by: Some("Юридическая защита"),
                        source: Some(Source {
                            gate: GateSlug::Analytics,
                            label: "Согласие в формах",
                        }),
                        ..row("Согласие на обработку данных")
                    },
                    Related {
                        replaced_by: Some("Юридическая защита"),
                        ..row("Антиспам / защита форм")
                    },
                ]
            }
        }
        _ => &[],
    }
}

/// A row's status: from its Gate 0 infrastructure row («Работает» → «Готово», «Не требуется», «Требует
/// доработки» → «В работе», «Не работает» / «Отсутствует» → «Проблема»), else «Не начато».
pub fn status(item: &Related, infra: &[InfraRow]) -> ServiceStatus {
    let tool = item
        .infra
        .and_then(|name| infra.iter().find(|r| r.name == name))
        .and_then(|r| r.status);
    match tool {
        Some(ToolStatus::Works) => ServiceStatus::Ready,
        Some(ToolStatus::NotNeeded) => ServiceStatus::NotNeeded,
        Some(ToolStatus::NeedsImprovement) => ServiceStatus::InProgress,
        Some(ToolStatus::Broken | ToolStatus::Missing) => ServiceStatus::Problem,
        None => ServiceStatus::NotStarted,
    }
}

/// A row as the API sends it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[schema(as = TrafficRelatedRow)]
pub struct RelatedRow {
    pub title: String,
    /// The block that replaced the card; empty → none.
    pub replaced_by: String,
    /// The source gate; `None` → no link.
    pub source_gate: Option<GateSlug>,
    /// The displayed number of the source gate («Gate 0»).
    pub source_gate_number: Option<u8>,
    pub source_label: String,
    pub status: ServiceStatus,
}

pub fn rows(block: &str, infra: &[InfraRow], disabled: &BTreeSet<String>) -> Vec<RelatedRow> {
    related(block)
        .iter()
        .filter(|r| {
            r.source.is_none_or(|source| {
                source.gate != GateSlug::StartingPoint
                    || !disabled.contains(&tool_key(source.label))
            })
        })
        .map(|r| RelatedRow {
            title: r.title.to_owned(),
            replaced_by: r.replaced_by.unwrap_or_default().to_owned(),
            source_gate: r.source.map(|s| s.gate),
            source_gate_number: r.source.map(|s| s.gate.definition().display_number),
            source_label: r.source.map(|s| s.label).unwrap_or_default().to_owned(),
            status: status(r, infra),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn infra(name: &str, status: Option<ToolStatus>) -> InfraRow {
        InfraRow {
            key: None,
            name: name.to_owned(),
            hint: None,
            group: None,
            status,
            comment: None,
        }
    }

    /// docs/domain/01-gates-0-2.md «Gate 2 · Связанные настройки»: rows per block, in live order.
    #[test]
    fn related_settings_rows() {
        assert_eq!(related("company-leads").len(), 8);
        assert_eq!(related("company-safety").len(), 3);
        assert_eq!(related("company-yandex-direct").len(), 0);
        let r = rows("company-leads", &[], &BTreeSet::new());
        assert_eq!(r[0].replaced_by, "Приём заявок");
        assert_eq!(r[0].source_gate, Some(GateSlug::StartingPoint));
        assert_eq!(r[7].source_gate, Some(GateSlug::Implementation));
        assert_eq!(r[7].source_gate_number, Some(3));
        assert!(r.iter().all(|x| x.status == ServiceStatus::NotStarted));
    }

    /// «Gate 2 · Связанные настройки»: the cabinet rows follow Gate 0 «Инфраструктура».
    #[test]
    fn related_settings_status() {
        let row = &related("company-telegram-ads")[0];
        let st = |s| status(row, &[infra("Telegram Ads", s)]);
        assert_eq!(st(None), ServiceStatus::NotStarted);
        assert_eq!(st(Some(ToolStatus::Works)), ServiceStatus::Ready);
        assert_eq!(st(Some(ToolStatus::NotNeeded)), ServiceStatus::NotNeeded);
        assert_eq!(
            st(Some(ToolStatus::NeedsImprovement)),
            ServiceStatus::InProgress
        );
        assert_eq!(st(Some(ToolStatus::Missing)), ServiceStatus::Problem);
        // Rows without a Gate 0 row keep «Не начато».
        let leads = &related("company-leads")[0];
        assert_eq!(
            status(leads, &[infra("CRM", Some(ToolStatus::Works))]),
            ServiceStatus::NotStarted
        );
    }
}
