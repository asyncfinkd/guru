//! Independent outcome and checkpoint of one optional Direct report request.
use std::collections::BTreeMap;

use chrono::{NaiveDate, Utc};
use guru_db::oauth_accounts::Account;
use guru_domain::evaluation_tools::Tool;
use guru_integrations::yandex::direct::{ReportOutcome, ReportRequest};
use guru_jobs::{Job, JobError};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::direct_import::{PENDING_LIMIT, RETRYABLE, job_error, save_progress};
use crate::{AppState, error::ApiError, routes::yandex::with_token};

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AuxiliaryKind {
    Goal,
    Gallery,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AuxiliaryState {
    Received,
    Pending,
    Incomplete,
    Unavailable,
    NotApplicable,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AuxiliaryReport {
    pub kind: AuxiliaryKind,
    pub campaign_id: String,
    pub placement: Tool,
    pub goal_id: Option<String>,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub status: AuxiliaryState,
    pub reason: Option<String>,
    /// HTTP status mapped by GURU for an API failure, when available.
    pub http_status: Option<u16>,
    /// A previously confirmed value for the same unchanged core report is still displayed.
    #[serde(default)]
    pub retained: bool,
}

impl AuxiliaryReport {
    pub(super) fn complete(&self) -> bool {
        matches!(
            self.status,
            AuxiliaryState::Received | AuxiliaryState::NotApplicable
        )
    }
}

pub(super) enum Read {
    Ready(String),
    Pending {
        delay: u64,
        reason: String,
        http_status: Option<u16>,
    },
    Unavailable {
        reason: String,
        http_status: Option<u16>,
    },
}

impl Read {
    pub(super) fn delay(&self) -> u64 {
        match self {
            Self::Pending { delay, .. } => *delay,
            _ => 0,
        }
    }
    pub(super) fn status(&self) -> (AuxiliaryState, Option<String>, Option<u16>) {
        match self {
            Self::Ready(_) => (AuxiliaryState::Received, None, None),
            Self::Pending {
                reason,
                http_status,
                ..
            } => (AuxiliaryState::Pending, Some(reason.clone()), *http_status),
            Self::Unavailable {
                reason,
                http_status,
            } => (
                AuxiliaryState::Unavailable,
                Some(reason.clone()),
                *http_status,
            ),
        }
    }
}

/// The same job polls pending requests and retries transient failures without refetching ready data.
/// The provider's pending window and the number of transient retries remain bounded.
pub(super) async fn read(
    state: &AppState,
    job: &Job,
    account: &Account,
    request: &ReportRequest,
    goal: Option<&str>,
    progress: &mut BTreeMap<String, String>,
) -> Result<Read, JobError> {
    if let Some(text) = progress.get(&request.name) {
        return Ok(Read::Ready(text.clone()));
    }
    let terminal_key = format!("{}:aux_terminal", request.name);
    if let Some((reason, http_status)) = progress
        .get(&terminal_key)
        .and_then(|value| serde_json::from_str::<(String, Option<u16>)>(value).ok())
    {
        return Ok(Read::Unavailable {
            reason,
            http_status,
        });
    }
    let y = &state.integrations.yandex;
    let outcome = with_token(state, account, |token| async move {
        y.direct_report_with_goal(&token, request, goal).await
    })
    .await;
    let in_time = Utc::now() - job.created_at <= PENDING_LIMIT;
    let result = match outcome {
        Ok(ReportOutcome::Ready(text)) => {
            progress.insert(request.name.clone(), text.clone());
            save_progress(state, job, account, progress).await?;
            Ok(Read::Ready(text))
        }
        Ok(ReportOutcome::Pending { retry_after }) if in_time => Ok(Read::Pending {
            delay: retry_after,
            reason: "report_pending".into(),
            http_status: None,
        }),
        Ok(ReportOutcome::Pending { .. }) => Ok(Read::Unavailable {
            reason: "report_pending_timeout".into(),
            http_status: None,
        }),
        Err(
            error @ ApiError::Yandex {
                code: "authorization_revoked",
                ..
            },
        ) => Err(job_error(error)),
        Err(ApiError::Yandex {
            code,
            status,
            retry_after,
        }) => {
            let key = format!("{}:aux_retries", request.name);
            let retries = progress
                .get(&key)
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(0);
            if in_time && RETRYABLE.contains(&code) && retries < 3 {
                progress.insert(key, (retries + 1).to_string());
                save_progress(state, job, account, progress).await?;
                Ok(Read::Pending {
                    delay: retry_after.unwrap_or(30),
                    reason: code.into(),
                    http_status: Some(status.as_u16()),
                })
            } else {
                Ok(Read::Unavailable {
                    reason: code.into(),
                    http_status: Some(status.as_u16()),
                })
            }
        }
        Err(error) => Err(job_error(error)),
    }?;
    if let Read::Unavailable {
        reason,
        http_status,
    } = &result
    {
        progress.insert(
            terminal_key,
            serde_json::to_string(&(reason, http_status))
                .map_err(|_| JobError::fatal("internal"))?,
        );
        save_progress(state, job, account, progress).await?;
    }
    Ok(result)
}
