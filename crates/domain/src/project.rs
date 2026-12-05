//! Project-level invariants.

use thiserror::Error;

pub const PROJECT_NAME_MAX_CHARS: usize = 200;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProjectNameError {
    #[error("project name is empty")]
    Empty,
    #[error("project name is longer than {PROJECT_NAME_MAX_CHARS} characters")]
    TooLong,
}

/// Normalise a user-entered project name: trim, collapse inner whitespace, enforce length.
pub fn normalize_project_name(raw: &str) -> Result<String, ProjectNameError> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(ProjectNameError::Empty);
    }
    if name.chars().count() > PROJECT_NAME_MAX_CHARS {
        return Err(ProjectNameError::TooLong);
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_and_collapses_whitespace() {
        assert_eq!(
            normalize_project_name("  Коричное   яблоко \n").unwrap(),
            "Коричное яблоко"
        );
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(normalize_project_name("   "), Err(ProjectNameError::Empty));
    }

    #[test]
    fn counts_characters_not_bytes() {
        let ok = "я".repeat(PROJECT_NAME_MAX_CHARS);
        assert!(normalize_project_name(&ok).is_ok());
        let too_long = "я".repeat(PROJECT_NAME_MAX_CHARS + 1);
        assert_eq!(
            normalize_project_name(&too_long),
            Err(ProjectNameError::TooLong)
        );
    }
}
