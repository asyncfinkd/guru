//! Gate 0 blocks, statuses and progress (docs/domain/01-gates-0-2.md «Gate page: two sections»,
//! «Block statuses and gate progress»).

/// Block status as shown on the pill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlockStatus {
    #[default]
    NotStarted,
    InProgress,
    Ready,
    Problem,
    NotRequired,
}

impl BlockStatus {
    pub fn key(self) -> &'static str {
        match self {
            BlockStatus::NotStarted => "not_started",
            BlockStatus::InProgress => "in_progress",
            BlockStatus::Ready => "ready",
            BlockStatus::Problem => "problem",
            BlockStatus::NotRequired => "not_required",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Company,
    Product,
}

/// Gate 0 blocks in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    BasicInfo,
    ProjectGoal,
    BrandPurpose,
    Segmentation,
    Positioning,
    Usp,
    Offer,
    KeywordFoundation,
    MarketingSystem,
    Product,
}

impl Block {
    pub const ALL: [Block; 10] = [
        Block::BasicInfo,
        Block::ProjectGoal,
        Block::BrandPurpose,
        Block::Segmentation,
        Block::Positioning,
        Block::Usp,
        Block::Offer,
        Block::KeywordFoundation,
        Block::MarketingSystem,
        Block::Product,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Block::BasicInfo => "basic-info",
            Block::ProjectGoal => "project-goal",
            Block::BrandPurpose => "brand-purpose",
            Block::Segmentation => "segmentation",
            Block::Positioning => "positioning",
            Block::Usp => "usp",
            Block::Offer => "offer",
            Block::KeywordFoundation => "keyword-foundation",
            Block::MarketingSystem => "marketing-system",
            Block::Product => "product",
        }
    }

    pub fn scope(self) -> Scope {
        if self == Block::Product {
            Scope::Product
        } else {
            Scope::Company
        }
    }

    /// The USP block is optional and does not count towards gate progress.
    pub fn counted(self) -> bool {
        self != Block::Usp
    }
}

/// Facts the «Базовые сведения» block checks.
#[derive(Debug, Default, Clone, Copy)]
pub struct BasicFacts {
    pub name: bool,
    pub niche: bool,
    pub website: bool,
    pub geography: bool,
}

/// «Базовые сведения»: name, niche, website, geography required; description optional.
pub fn basic_info_status(f: BasicFacts) -> BlockStatus {
    let filled = [f.name, f.niche, f.website, f.geography]
        .into_iter()
        .filter(|x| *x)
        .count();
    match filled {
        0 => BlockStatus::NotStarted,
        4 => BlockStatus::Ready,
        _ => BlockStatus::InProgress,
    }
}

/// Statuses computed by other modules (e.g. `goal::status`).
#[derive(Debug, Clone, Copy)]
pub struct Computed {
    pub project_goal: BlockStatus,
    pub brand_purpose: BlockStatus,
    pub segmentation: BlockStatus,
    pub positioning: BlockStatus,
    pub usp: BlockStatus,
    pub offer: BlockStatus,
    pub keyword_foundation: BlockStatus,
    pub marketing_system: BlockStatus,
}

impl Default for Computed {
    fn default() -> Self {
        Computed {
            project_goal: BlockStatus::NotStarted,
            brand_purpose: BlockStatus::NotStarted,
            segmentation: BlockStatus::NotStarted,
            positioning: BlockStatus::NotStarted,
            usp: BlockStatus::NotRequired,
            offer: BlockStatus::NotStarted,
            keyword_foundation: BlockStatus::NotStarted,
            marketing_system: BlockStatus::NotStarted,
        }
    }
}

/// Status of every block. Blocks whose rules are not built yet are «Не начато»; the optional USP is «Не требуется».
pub fn block_statuses(basic: BasicFacts, computed: Computed) -> Vec<(Block, BlockStatus)> {
    Block::ALL
        .into_iter()
        .map(|b| {
            let s = match b {
                Block::BasicInfo => basic_info_status(basic),
                Block::ProjectGoal => computed.project_goal,
                Block::BrandPurpose => computed.brand_purpose,
                Block::Segmentation => computed.segmentation,
                Block::Positioning => computed.positioning,
                Block::Usp => computed.usp,
                Block::Offer => computed.offer,
                Block::KeywordFoundation => computed.keyword_foundation,
                Block::MarketingSystem => computed.marketing_system,
                _ => BlockStatus::NotStarted,
            };
            (b, s)
        })
        .collect()
}

/// Gate progress, 0–100: round(100 · (ready + not_required + 0.5 · (in_progress + problem)) / counted).
pub fn progress(statuses: &[(Block, BlockStatus)]) -> u8 {
    percent(
        &statuses
            .iter()
            .filter(|(b, _)| b.counted())
            .map(|(_, s)| *s)
            .collect::<Vec<_>>(),
    )
}

/// The progress formula over counted statuses (shared by every gate).
pub fn percent(counted: &[BlockStatus]) -> u8 {
    if counted.is_empty() {
        return 0;
    }
    let halves: usize = counted
        .iter()
        .map(|s| match s {
            BlockStatus::Ready | BlockStatus::NotRequired => 2,
            BlockStatus::InProgress | BlockStatus::Problem => 1,
            BlockStatus::NotStarted => 0,
        })
        .sum();
    // round(100 · halves / (2 · n)), half up, in integers.
    let n2 = 2 * counted.len();
    ((200 * halves + n2) / (2 * n2)) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «Gate page: two sections»: 9 counted blocks, USP is not counted.
    #[test]
    fn gate0_has_nine_counted_blocks_in_order() {
        let keys: Vec<&str> = Block::ALL.iter().map(|b| b.key()).collect();
        assert_eq!(keys[0], "basic-info");
        assert_eq!(keys[8], "marketing-system");
        assert_eq!(Block::ALL.iter().filter(|b| b.counted()).count(), 9);
        assert!(!Block::Usp.counted());
        assert_eq!(Block::Product.scope(), Scope::Product);
    }

    /// «Block statuses and gate progress»: Базовые сведения.
    #[test]
    fn block_statuses_basic_info() {
        assert_eq!(
            basic_info_status(BasicFacts::default()),
            BlockStatus::NotStarted
        );
        let some = BasicFacts {
            name: true,
            ..Default::default()
        };
        assert_eq!(basic_info_status(some), BlockStatus::InProgress);
        let all = BasicFacts {
            name: true,
            niche: true,
            website: true,
            geography: true,
        };
        assert_eq!(basic_info_status(all), BlockStatus::Ready);
    }

    /// «Block statuses and gate progress»: weighted progress.
    #[test]
    fn block_statuses_gate_progress() {
        let only_name = BasicFacts {
            name: true,
            ..Default::default()
        };
        // one in-progress block of 9 → 0.5/9 = 5.6% → 6
        assert_eq!(progress(&block_statuses(only_name, Computed::default())), 6);
        let all = BasicFacts {
            name: true,
            niche: true,
            website: true,
            geography: true,
        };
        // one ready of 9 → 11.1% → 11
        assert_eq!(progress(&block_statuses(all, Computed::default())), 11);
        assert_eq!(progress(&[]), 0);
        let goal_ready = Computed {
            project_goal: BlockStatus::Ready,
            ..Computed::default()
        };
        // two ready of 9 → 22.2% → 22
        assert_eq!(progress(&block_statuses(all, goal_ready)), 22);
        let every_ready: Vec<_> = Block::ALL
            .iter()
            .map(|b| (*b, BlockStatus::Ready))
            .collect();
        assert_eq!(progress(&every_ready), 100);
    }
}
