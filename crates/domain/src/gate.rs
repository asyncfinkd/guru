//! Gate definitions. Source of truth for gate order and display numbers.
//!
//! See `docs/domain/00-gates-overview.md` («The numbering trap»). Legacy storage ids
//! (`gate-0`…`gate-8`) differ from displayed numbers; new code uses [`GateSlug`] only.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Stable identifier of a gate in the new system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "kebab-case")]
pub enum GateSlug {
    StartingPoint,
    Analytics,
    TrafficReadiness,
    Implementation,
    Evaluation,
    Forecasting,
    Calendar,
    Reports,
}

/// Static description of a gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct GateDefinition {
    pub slug: GateSlug,
    /// Number shown in the UI. Gate 6 does not exist (legacy gap preserved for users).
    pub display_number: u8,
    /// Russian title shown in the UI.
    pub title: &'static str,
    /// Whether the gate appears in the main navigation. The calendar is embedded in Implementation.
    pub in_navigation: bool,
}

impl GateSlug {
    /// All gates in navigation order.
    pub const ALL: [GateSlug; 8] = [
        GateSlug::StartingPoint,
        GateSlug::Analytics,
        GateSlug::TrafficReadiness,
        GateSlug::Implementation,
        GateSlug::Evaluation,
        GateSlug::Forecasting,
        GateSlug::Calendar,
        GateSlug::Reports,
    ];

    pub const fn definition(self) -> GateDefinition {
        let (display_number, title, in_navigation) = match self {
            GateSlug::StartingPoint => (0, "Точка отсчёта", true),
            GateSlug::Analytics => (1, "Аналитика", true),
            GateSlug::TrafficReadiness => (2, "Готовность к трафику", true),
            GateSlug::Implementation => (3, "Реализация", true),
            GateSlug::Evaluation => (4, "Оценка и оптимизация", true),
            GateSlug::Forecasting => (5, "Стратегия и прогнозирование", true),
            GateSlug::Calendar => (7, "Маркетинговый календарь событий", false),
            GateSlug::Reports => (6, "Отчёты и журнал выполнения", true),
        };
        GateDefinition {
            slug: self,
            display_number,
            title,
            in_navigation,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            GateSlug::StartingPoint => "starting-point",
            GateSlug::Analytics => "analytics",
            GateSlug::TrafficReadiness => "traffic-readiness",
            GateSlug::Implementation => "implementation",
            GateSlug::Evaluation => "evaluation",
            GateSlug::Forecasting => "forecasting",
            GateSlug::Calendar => "calendar",
            GateSlug::Reports => "reports",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|g| g.as_str() == s)
    }
}

/// Gate id as stored in legacy workspaces (`gate-0`…`gate-8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyGateId(pub u8);

impl LegacyGateId {
    pub fn parse(s: &str) -> Option<Self> {
        let n: u8 = s.strip_prefix("gate-")?.parse().ok()?;
        (n <= 8).then_some(LegacyGateId(n))
    }

    /// Map a legacy storage id to the new slug. `gate-8` is an alias of `gate-3`.
    pub fn to_slug(self) -> GateSlug {
        match self.0 {
            0 => GateSlug::StartingPoint,
            1 => GateSlug::Analytics,
            2 => GateSlug::TrafficReadiness,
            3 | 8 => GateSlug::Forecasting,
            4 => GateSlug::Implementation,
            5 => GateSlug::Evaluation,
            6 => GateSlug::Calendar,
            _ => GateSlug::Reports,
        }
    }
}

/// Gate definitions in navigation order.
pub fn all_gates() -> Vec<GateDefinition> {
    GateSlug::ALL
        .into_iter()
        .map(GateSlug::definition)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// docs/domain/00-gates-overview.md — «The numbering trap» table.
    #[test]
    fn overview_numbering_trap_legacy_ids_map_to_displayed_numbers() {
        let expected = [
            ("gate-0", 0),
            ("gate-1", 1),
            ("gate-2", 2),
            ("gate-4", 3),
            ("gate-5", 4),
            ("gate-3", 5),
            ("gate-8", 5),
            ("gate-6", 7),
            ("gate-7", 6),
        ];
        for (legacy, shown) in expected {
            let slug = LegacyGateId::parse(legacy).unwrap().to_slug();
            assert_eq!(slug.definition().display_number, shown, "{legacy}");
        }
    }

    /// docs/domain/00-gates-overview.md — visible gates are numbered 0–6 without gaps.
    #[test]
    fn overview_navigation_numbers_are_contiguous() {
        let shown: Vec<u8> = all_gates()
            .into_iter()
            .filter(|g| g.in_navigation)
            .map(|g| g.display_number)
            .collect();
        assert_eq!(shown, vec![0, 1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn overview_calendar_is_hidden_from_navigation() {
        let hidden: Vec<_> = all_gates()
            .into_iter()
            .filter(|g| !g.in_navigation)
            .map(|g| g.slug)
            .collect();
        assert_eq!(hidden, vec![GateSlug::Calendar]);
    }

    #[test]
    fn slugs_round_trip() {
        for g in GateSlug::ALL {
            assert_eq!(GateSlug::parse(g.as_str()), Some(g));
        }
        assert_eq!(GateSlug::parse("gate-0"), None);
    }

    #[test]
    fn legacy_id_rejects_garbage() {
        assert!(LegacyGateId::parse("gate-9").is_none());
        assert!(LegacyGateId::parse("gate-import-123").is_none());
        assert!(LegacyGateId::parse("card-1").is_none());
    }

    #[test]
    fn serde_matches_as_str() {
        for g in GateSlug::ALL {
            let json = serde_json::to_string(&g).unwrap();
            assert_eq!(json, format!("\"{}\"", g.as_str()));
        }
    }
}
