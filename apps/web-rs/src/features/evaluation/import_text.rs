//! The texts of an import: its issues, why a file was refused and the type of a
//! history row. Port of the message half of `import-api.ts`.

use guru_contracts::{
    EvalHistoryItem, EvalImportCommitError, EvalImportFailure, EvalImportIssue, EvalImportKind,
    EvalImportParseError, EvalImportParseIssue, EvalImportRowProblem, EvalImportSearchError,
};
use serde::Serialize;

use crate::i18n::{t, ta};

pub(super) fn ti(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("evaluation.imports.{key}"), args)
}

/// The tag of an answer that has one form per kind.
pub(super) fn kind(value: &impl Serialize) -> String {
    let value = serde_json::to_value(value).unwrap_or_default();
    value["kind"].as_str().unwrap_or_default().to_owned()
}

fn file_issue(issue: &EvalImportParseIssue) -> String {
    match issue {
        EvalImportParseIssue::Row { problem, row } => {
            let value = match problem {
                EvalImportRowProblem::NotNumber { value } => value,
                _ => "",
            };
            let problem = ti(
                &format!("file.problems.{}", kind(problem)),
                &[("value", value)],
            );
            ti(
                "file.row",
                &[("row", &row.to_string()), ("problem", &problem)],
            )
        }
        EvalImportParseIssue::MultipleValues { field } => {
            ti("file.multiple_values", &[("field", field)])
        }
        EvalImportParseIssue::AmbiguousConversions => ti("file.ambiguous_conversions", &[]),
    }
}

/// One issue line of the preview.
pub fn issue_message(issue: &EvalImportIssue) -> String {
    match issue {
        EvalImportIssue::File { issue } => file_issue(issue),
        EvalImportIssue::RowWithoutId { row }
        | EvalImportIssue::RowOutsidePeriod { row }
        | EvalImportIssue::RowProductMismatch { row } => ti(
            &format!("issues.{}", kind(issue)),
            &[("row", &row.to_string())],
        ),
        _ => ti(&format!("issues.{}", kind(issue)), &[]),
    }
}

/// Why a file was refused, as the alert shows it.
pub fn failure_messages(failure: &EvalImportFailure) -> Vec<String> {
    if failure.too_many_rows {
        return vec![ti("tooManyRows", &[])];
    }
    if failure.structure_wrong_tool {
        return vec![ti("structureWrongTool", &[])];
    }
    if failure.placement_not_confirmed {
        return vec![ti("placementNotConfirmed", &[])];
    }
    if let Some(parse) = &failure.parse {
        let value = match parse {
            EvalImportParseError::StructureTechnicalId { value } => value,
            _ => "",
        };
        return vec![ti(&format!("parse.{}", kind(parse)), &[("value", value)])];
    }
    if let Some(search) = &failure.search {
        return match search {
            EvalImportSearchError::File { issues } => issues.iter().map(file_issue).collect(),
            EvalImportSearchError::WrongPanel { panel } => {
                let panel = t(&format!(
                    "evaluation.search.panels.{}.title",
                    panel.as_str()
                ));
                vec![ti("search.wrong_panel", &[("panel", &panel)])]
            }
            _ => vec![ti(&format!("search.{}", kind(search)), &[])],
        };
    }
    match &failure.commit {
        Some(EvalImportCommitError::Issues { issues }) => {
            issues.iter().map(issue_message).collect()
        }
        Some(commit) => vec![ti(&format!("commit.{}", kind(commit)), &[])],
        None => vec![t("errors.generic")],
    }
}

/// «Тип»: the report type, «Структура кампании» or «—».
pub fn history_type(item: &EvalHistoryItem) -> String {
    match (item.kind, item.report_type) {
        (EvalImportKind::Structure, _) => ti("kinds.structure", &[]),
        (_, Some(report)) => ti(&format!("reportTypes.{}", report.as_str()), &[]),
        _ => ti("kinds.failed", &[]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guru_contracts::EvalImportSearchKind;

    fn failure() -> EvalImportFailure {
        EvalImportFailure {
            commit: None,
            parse: None,
            placement_not_confirmed: false,
            search: None,
            structure_wrong_tool: false,
            too_many_rows: false,
        }
    }

    #[test]
    fn issues_name_their_row_and_value() {
        let issue = EvalImportParseIssue::Row {
            row: 7,
            problem: EvalImportRowProblem::NotNumber { value: "x1".into() },
        };
        assert_eq!(
            issue_message(&EvalImportIssue::File { issue }),
            "Строка 7: не число: x1"
        );
        let outside = issue_message(&EvalImportIssue::RowOutsidePeriod { row: 3 });
        assert!(outside.contains('3'), "{outside}");
        let required = issue_message(&EvalImportIssue::ToolRequired);
        assert!(!required.contains("evaluation."), "{required}");
    }

    #[test]
    fn a_refused_file_says_why() {
        let search = |error| {
            failure_messages(&EvalImportFailure {
                search: Some(error),
                ..failure()
            })
        };
        assert_eq!(
            search(EvalImportSearchError::NotXlsx),
            ["Поддерживается формат XLSX."]
        );
        let panel = EvalImportSearchError::WrongPanel {
            panel: EvalImportSearchKind::Campaigns,
        };
        assert!(search(panel)[0].starts_with("Загрузите файл в инструмент «"));
        let commit = EvalImportCommitError::Issues {
            issues: vec![
                EvalImportIssue::NotConfirmed,
                EvalImportIssue::PeriodInvalid,
            ],
        };
        let messages = failure_messages(&EvalImportFailure {
            commit: Some(commit),
            ..failure()
        });
        assert_eq!(messages.len(), 2);
        let technical = EvalImportParseError::StructureTechnicalId {
            value: "A-1".into(),
        };
        let messages = failure_messages(&EvalImportFailure {
            parse: Some(technical),
            ..failure()
        });
        assert!(messages[0].contains("A-1"), "{messages:?}");
        assert_eq!(failure_messages(&failure()), [t("errors.generic")]);
    }
}
