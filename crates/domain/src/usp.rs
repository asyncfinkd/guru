//! Gate 0 «УТП · Компания» (docs/domain/01-gates-0-2.md).

use crate::gate0::BlockStatus;
use crate::text::{self, TextError};

pub const FIELD_MAX_CHARS: usize = 2000;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Usp {
    /// «Что получает клиент».
    pub client_gets: Option<String>,
    /// «Что меняется для клиента».
    pub client_change: Option<String>,
    /// «Уникальность».
    pub uniqueness: Option<String>,
    /// «Сила предложения».
    pub strength: Option<String>,
    /// «Единая формулировка УТП».
    pub unified: Option<String>,
}

fn filled(v: &Option<String>) -> bool {
    v.as_deref().is_some_and(|s| !s.trim().is_empty())
}

impl Usp {
    /// Any field filled: «Удалить УТП» is offered and the block is touched.
    pub fn has_content(&self) -> bool {
        [
            &self.client_gets,
            &self.client_change,
            &self.uniqueness,
            &self.strength,
            &self.unified,
        ]
        .into_iter()
        .any(filled)
    }
}

/// Trim each field; empty → not set. Returns the failing field name.
pub fn validate(input: Usp) -> Result<Usp, (&'static str, TextError)> {
    let f = |name: &'static str, v: Option<String>| {
        text::optional_text(v.as_deref(), FIELD_MAX_CHARS).map_err(|e| (name, e))
    };
    Ok(Usp {
        client_gets: f("client_gets", input.client_gets)?,
        client_change: f("client_change", input.client_change)?,
        uniqueness: f("uniqueness", input.uniqueness)?,
        strength: f("strength", input.strength)?,
        unified: f("unified", input.unified)?,
    })
}

/// Optional block: untouched → not required; unified filled → ready; otherwise in progress.
pub fn status(u: &Usp) -> BlockStatus {
    if filled(&u.unified) {
        BlockStatus::Ready
    } else if u.has_content() {
        BlockStatus::InProgress
    } else {
        BlockStatus::NotRequired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «УТП · Компания»: status.
    #[test]
    fn usp_status() {
        assert_eq!(status(&Usp::default()), BlockStatus::NotRequired);
        let part = Usp {
            strength: Some("подарок с историей".into()),
            ..Default::default()
        };
        assert!(part.has_content());
        assert_eq!(status(&part), BlockStatus::InProgress);
        let unified = Usp {
            unified: Some("Вещь в одном экземпляре".into()),
            ..Default::default()
        };
        assert_eq!(status(&unified), BlockStatus::Ready);
    }

    /// «УТП · Компания»: text rules.
    #[test]
    fn usp_validation() {
        let v = validate(Usp {
            client_gets: Some("  вещь ".into()),
            unified: Some(" ".into()),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(v.client_gets.as_deref(), Some("вещь"));
        assert_eq!(v.unified, None);
        let e = validate(Usp {
            uniqueness: Some("я".repeat(2001)),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.0, "uniqueness");
    }
}
