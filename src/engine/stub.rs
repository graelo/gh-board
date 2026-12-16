use tokio::sync::mpsc::UnboundedReceiver;

use crate::types::{Issue, Notification, PullRequest};

use super::interface::{Engine, EngineHandle, Event, Request};

/// A stub engine that serves pre-loaded fixture data without any network calls.
///
/// Useful for integration tests and UI demos that must not require a `GITHUB_TOKEN`.
#[derive(Default)]
pub struct StubEngine {
    prs: Vec<PullRequest>,
    issues: Vec<Issue>,
    notifications: Vec<Notification>,
}

impl StubEngine {
    pub fn new(
        prs: Vec<PullRequest>,
        issues: Vec<Issue>,
        notifications: Vec<Notification>,
    ) -> Self {
        Self {
            prs,
            issues,
            notifications,
        }
    }
}

impl Engine for StubEngine {
    fn start(self) -> EngineHandle {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<Request>();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().expect("stub tokio runtime");
            rt.block_on(self.run_loop(rx));
        });
        EngineHandle::new(tx)
    }
}

impl StubEngine {
    #[expect(clippy::match_same_arms, clippy::too_many_lines)]
    async fn run_loop(self, mut rx: UnboundedReceiver<Request>) {
        while let Some(req) = rx.recv().await {
            match req {
                Request::FetchPrs {
                    filter_idx,
                    reply_tx,
                    ..
                } => {
                    let _ = reply_tx.send(Event::PrsFetched {
                        filter_idx,
                        prs: self.prs.clone(),
                        rate_limit: None,
                    });
                }
                Request::FetchIssues {
                    filter_idx,
                    reply_tx,
                    ..
                } => {
                    let _ = reply_tx.send(Event::IssuesFetched {
                        filter_idx,
                        issues: self.issues.clone(),
                        rate_limit: None,
                    });
                }

                // Actions — return empty list
                Request::FetchActions {
                    filter_idx,
                    reply_tx,
                    ..
                } => {
                    let _ = reply_tx.send(Event::ActionsFetched {
                        filter_idx,
                        runs: vec![],
                        rate_limit: None,
                    });
                }

                // Alerts — return empty list
                Request::FetchAlerts {
                    filter_idx,
                    reply_tx,
                    ..
                } => {
                    let _ = reply_tx.send(Event::AlertsFetched {
                        filter_idx,
                        alerts: vec![],
                        rate_limit: None,
                    });
                }

                // Secret locations — return empty list
                Request::FetchSecretLocations {
                    alert_number,
                    reply_tx,
                    ..
                } => {
                    let _ = reply_tx.send(Event::SecretLocationsFetched {
                        alert_number,
                        locations: vec![],
                        rate_limit: None,
                    });
                }

                // Run jobs — return empty list
                Request::FetchRunJobs {
                    run_id, reply_tx, ..
                } => {
                    let _ = reply_tx.send(Event::RunJobsFetched {
                        run_id,
                        jobs: vec![],
                        rate_limit: None,
                    });
                }

                // Single run by ID — return None (not found)
                Request::FetchRunById {
                    run_id, reply_tx, ..
                } => {
                    let _ = reply_tx.send(Event::SingleRunFetched {
                        run_id,
                        run: None,
                        rate_limit: None,
                    });
                }

                Request::FetchNotifications {
                    filter_idx,
                    reply_tx,
                    ..
                } => {
                    let _ = reply_tx.send(Event::NotificationsFetched {
                        filter_idx,
                        notifications: self.notifications.clone(),
                        rate_limit: None,
                    });
                }
                Request::FetchPrDetail { reply_tx, .. }
                | Request::PrefetchPrDetails { reply_tx, .. } => {
                    let _ = reply_tx.send(Event::FetchError {
                        context: "stub".into(),
                        message: "no detail in stub".into(),
                    });
                }
                Request::FetchIssueDetail { reply_tx, .. }
                | Request::RefreshPr { reply_tx, .. }
                | Request::RefreshIssue { reply_tx, .. } => {
                    let _ = reply_tx.send(Event::FetchError {
                        context: "stub".into(),
                        message: "no detail in stub".into(),
                    });
                }
                Request::FetchRepoLabels { reply_tx, .. } => {
                    let _ = reply_tx.send(Event::RepoLabelsFetched {
                        labels: vec![],
                        rate_limit: None,
                    });
                }
                Request::FetchRepoCollaborators { reply_tx, .. } => {
                    let _ = reply_tx.send(Event::RepoCollaboratorsFetched {
                        logins: vec![],
                        rate_limit: None,
                    });
                }

                // Refresh registration — ignored by stub
                Request::RegisterRefresh { .. } => {}

                // All mutations succeed instantly
                Request::ApprovePr { reply_tx, .. }
                | Request::MergePr { reply_tx, .. }
                | Request::ClosePr { reply_tx, .. }
                | Request::ReopenPr { reply_tx, .. }
                | Request::AddPrComment { reply_tx, .. }
                | Request::UpdateBranch { reply_tx, .. }
                | Request::ReadyForReview { reply_tx, .. }
                | Request::SetPrAssignees { reply_tx, .. }
                | Request::SetPrLabels { reply_tx, .. }
                | Request::CloseIssue { reply_tx, .. }
                | Request::ReopenIssue { reply_tx, .. }
                | Request::AddIssueComment { reply_tx, .. }
                | Request::SetIssueLabels { reply_tx, .. }
                | Request::SetIssueAssignees { reply_tx, .. }
                | Request::RerunWorkflowRun { reply_tx, .. }
                | Request::CancelWorkflowRun { reply_tx, .. }
                | Request::MarkNotificationRead { reply_tx, .. }
                | Request::MarkAllNotificationsRead { reply_tx }
                | Request::UnsubscribeNotification { reply_tx, .. } => {
                    let _ = reply_tx.send(Event::MutationOk {
                        description: "stub ok".into(),
                    });
                }

                // Watch/Unwatch — stub immediately reports completed
                Request::WatchRun {
                    run_id, reply_tx, ..
                } => {
                    let _ = reply_tx.send(Event::WatchedRunUpdated {
                        run_id,
                        run: crate::types::WorkflowRun {
                            id: run_id,
                            name: "stub-workflow".into(),
                            display_title: "stub run".into(),
                            status: crate::types::RunStatus::Completed,
                            conclusion: Some(crate::types::RunConclusion::Success),
                            event: "push".into(),
                            head_branch: None,
                            actor: None,
                            run_number: 1,
                            html_url: String::new(),
                            created_at: jiff::Timestamp::now(),
                            updated_at: jiff::Timestamp::now(),
                            run_started_at: None,
                        },
                        completed: true,
                        jobs: None,
                        rate_limit: None,
                    });
                }
                Request::UnwatchRun { .. } => {}

                Request::Shutdown => break,
            }
        }
    }
}
