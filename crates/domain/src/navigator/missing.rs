//! «Что мешает готовности · Не хватает:» / «Что заполнить» (docs/domain/05-navigator.md «What blocks readiness»;
//! legacy `nowGuideMissingDetails`, live 2.3.526): what keeps one step of a quick route from «Готово», as a list of
//! the block's own fields, steps or checks with a deep link each, or a note when there is nothing to list.

use crate::gate0::BlockStatus;

/// A note shown instead of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// «Всё заполнено».
    AllFilled,
    /// «Не требуется».
    NotRequired,
    /// «Нет поля для заполнения: нужно решение» — the block has no field the user could fill.
    NeedsDecision,
    /// «Отмечено «Реализовано»» (the footer card).
    FooterImplemented,
    /// «Отмечено «Не учитывать»» (the footer card).
    FooterExcluded,
    /// «Решение по футеру не выбрано.» with «Выберите «Реализовано» или «Не учитывать»».
    FooterUndecided,
}

/// One line of «Не хватает:».
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// A field of the block (its key names the field on the page and its label); `filled`: the field has a value
    /// but the block is still not ready («Проверьте поле …» rather than «Заполните поле …»).
    Field { field: &'static str, filled: bool },
    /// A step of the block not done yet: «Шаг NN: <title>» (`number` counts from 1 in the block's order).
    Step {
        id: String,
        number: usize,
        title: String,
    },
    /// «Проверить сайт: получить актуальный результат автоматически».
    SiteCheck,
    /// «Заполните блок»: the block has no field-level list.
    Block,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Missing {
    pub note: Option<Note>,
    pub items: Vec<Item>,
}

/// What the block can say about its gaps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The block's fields in page order, (field, filled); the list is the empty ones.
    Fields(Vec<(&'static str, bool)>),
    /// One field that is always listed (a tool card's «Сервис»: «Заполните поле» when empty, «Проверьте поле» else).
    Control { field: &'static str, filled: bool },
    /// The block's steps in page order, (id, title, done); the list is the steps not done.
    Steps(Vec<(String, String, bool)>),
    /// «Домен и HTTPS»: the automatic site check.
    SiteCheck,
    /// No field to fill: a decision is needed («Что мы доносим до клиента», most 5A tools).
    Decision,
    /// The footer card: «Реализовано» or «Не учитывать» decides.
    Footer,
    /// No field-level list in this build: «Заполните блок».
    Block,
}

/// How many lines «Не хватает:» shows; the rest is «и ещё N групп».
pub const SHOWN: usize = 3;

/// The gaps of one step with status `status` (legacy `nowGuideMissingDetails`): «Готово» → «Всё заполнено», «Не
/// требуется» → «Не требуется» (the footer says which mark was set); otherwise the source's list, «Заполните блок» when
/// the list would be empty.
pub fn missing(status: BlockStatus, source: Source) -> Missing {
    let note = |n| Missing {
        note: Some(n),
        items: Vec::new(),
    };
    if source == Source::Footer {
        return note(match status {
            BlockStatus::Ready => Note::FooterImplemented,
            BlockStatus::NotRequired => Note::FooterExcluded,
            _ => Note::FooterUndecided,
        });
    }
    match status {
        BlockStatus::Ready => return note(Note::AllFilled),
        BlockStatus::NotRequired => return note(Note::NotRequired),
        _ => {}
    }
    let items: Vec<Item> = match source {
        Source::Fields(fields) => fields
            .into_iter()
            .filter(|(_, filled)| !filled)
            .map(|(field, _)| Item::Field {
                field,
                filled: false,
            })
            .collect(),
        Source::Control { field, filled } => vec![Item::Field { field, filled }],
        Source::Steps(steps) => steps
            .into_iter()
            .enumerate()
            .filter(|(_, (_, _, done))| !done)
            .map(|(i, (id, title, _))| Item::Step {
                id,
                number: i + 1,
                title,
            })
            .collect(),
        Source::SiteCheck => vec![Item::SiteCheck],
        Source::Decision => return note(Note::NeedsDecision),
        Source::Footer | Source::Block => Vec::new(),
    };
    Missing {
        note: None,
        items: if items.is_empty() {
            vec![Item::Block]
        } else {
            items
        },
    }
}

impl Missing {
    /// «Что мешает готовности» (shown open) rather than «Что заполнить»: an undecided footer, or a step «В работе»
    /// with a concrete gap (legacy `showMissing`).
    pub fn blocking(&self, status: BlockStatus) -> bool {
        self.note == Some(Note::FooterUndecided)
            || (status == BlockStatus::InProgress && self.items.iter().any(|i| *i != Item::Block))
    }

    /// «и ещё N групп»: the lines past the first [`SHOWN`].
    pub fn more(&self) -> usize {
        self.items.len().saturating_sub(SHOWN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use BlockStatus::*;

    /// 05 «What blocks readiness»: notes for done steps, the empty fields, «Заполните блок» when nothing is listed.
    #[test]
    fn what_blocks_readiness_missing_lists() {
        let fields = || {
            Source::Fields(vec![
                ("functional", true),
                ("higher", false),
                ("unified", false),
            ])
        };
        assert_eq!(missing(Ready, fields()).note, Some(Note::AllFilled));
        assert_eq!(missing(NotRequired, fields()).note, Some(Note::NotRequired));
        let m = missing(InProgress, fields());
        assert_eq!(
            m.items,
            [
                Item::Field {
                    field: "higher",
                    filled: false
                },
                Item::Field {
                    field: "unified",
                    filled: false
                }
            ]
        );
        assert!(m.blocking(InProgress));
        assert!(!m.blocking(NotStarted));
        let none = missing(InProgress, Source::Fields(vec![("a", true)]));
        assert_eq!(none.items, [Item::Block]);
        assert!(!none.blocking(InProgress));
        assert_eq!(missing(NotStarted, Source::Block).items, [Item::Block]);
        assert_eq!(
            missing(NotStarted, Source::Decision).note,
            Some(Note::NeedsDecision)
        );
    }

    /// 05 «What blocks readiness»: steps keep their number in the block; «и ещё N групп» past three lines.
    #[test]
    fn what_blocks_readiness_steps_and_more() {
        let steps = (1..=6)
            .map(|n| (format!("s{n}"), format!("Шаг {n}"), n == 2))
            .collect();
        let m = missing(NotStarted, Source::Steps(steps));
        assert_eq!(m.items.len(), 5);
        assert_eq!(
            m.items[1],
            Item::Step {
                id: "s3".into(),
                number: 3,
                title: "Шаг 3".into()
            }
        );
        assert_eq!(m.more(), 2);
        let c = missing(
            NotStarted,
            Source::Control {
                field: "service",
                filled: true,
            },
        );
        assert_eq!(
            c.items,
            [Item::Field {
                field: "service",
                filled: true
            }]
        );
    }

    /// 05 «What blocks readiness»: the footer card says which mark decides.
    #[test]
    fn what_blocks_readiness_footer() {
        assert_eq!(
            missing(Ready, Source::Footer).note,
            Some(Note::FooterImplemented)
        );
        assert_eq!(
            missing(NotRequired, Source::Footer).note,
            Some(Note::FooterExcluded)
        );
        let m = missing(NotStarted, Source::Footer);
        assert_eq!(m.note, Some(Note::FooterUndecided));
        assert!(m.blocking(NotStarted));
    }
}
