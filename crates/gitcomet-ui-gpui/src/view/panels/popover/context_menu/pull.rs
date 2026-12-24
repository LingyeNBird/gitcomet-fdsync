use super::*;
use gitcomet_state::model::{AutoFetchStatus, RepoAutoFetchState};

fn auto_fetch_status_text(enabled: bool, state: &RepoAutoFetchState) -> Option<SharedString> {
    if !enabled {
        return Some(crate::tr!("ctx.auto_fetch_off"));
    }
    match &state.status {
        AutoFetchStatus::Idle => Some(crate::tr!("ctx.auto_fetch_waiting")),
        AutoFetchStatus::Running => Some(crate::tr!("ctx.auto_fetch_running")),
        AutoFetchStatus::Succeeded { .. } => None,
        AutoFetchStatus::Failed { .. } => Some(crate::tr!("ctx.auto_fetch_failed")),
    }
}

pub(in super::super) fn auto_fetch_failure_description(
    error: &gitcomet_core::error::Error,
) -> String {
    error.to_string().replace(['\r', '\n'], " ")
}

pub(in super::super) fn auto_fetch_auth_recovery_hint(
    error: &gitcomet_core::error::Error,
) -> Option<SharedString> {
    let gitcomet_core::error::ErrorKind::Git(failure) = error.kind() else {
        return None;
    };
    let Some(
        gitcomet_core::auth::AuthOutcome::NeedsInput(challenge)
        | gitcomet_core::auth::AuthOutcome::Rejected(challenge),
    ) = failure.auth_outcome()
    else {
        return None;
    };
    Some(match challenge.kind {
        gitcomet_core::auth::GitAuthKind::HostVerification => {
            crate::tr!("ctx.auto_fetch_review_host")
        }
        gitcomet_core::auth::GitAuthKind::UsernamePassword
        | gitcomet_core::auth::GitAuthKind::Passphrase => crate::tr!("ctx.auto_fetch_sign_in"),
    })
}

fn auto_fetch_status_items(
    enabled: bool,
    state: &RepoAutoFetchState,
    format: DateTimeFormat,
    timezone: Timezone,
    show_timezone: bool,
) -> Vec<ContextMenuItem> {
    let mut items: Vec<_> = auto_fetch_status_text(enabled, state)
        .into_iter()
        .map(|text| ContextMenuItem::Label(text.into()))
        .collect();
    if enabled && let AutoFetchStatus::Failed { error, .. } = &state.status {
        items.push(ContextMenuItem::Description(
            components::ContextMenuText::single_line_with_tooltip(auto_fetch_failure_description(
                error,
            )),
        ));
        if let Some(hint) = auto_fetch_auth_recovery_hint(error) {
            items.push(ContextMenuItem::Description(hint.into()));
        }
    }
    if enabled && !state.paused_remotes.is_empty() {
        let remotes = state.paused_remotes.join(", ");
        items.push(ContextMenuItem::Description(
            crate::tr!("ctx.auto_fetch_paused_for", remotes = remotes).into(),
        ));
    } else if enabled
        && matches!(state.status, AutoFetchStatus::Failed { .. })
        && let Some(at) = state.retry_at
    {
        let mut timestamp = String::new();
        format_datetime_into(&mut timestamp, at, format, timezone, show_timezone);
        items.push(ContextMenuItem::Label(
            crate::tr!("ctx.auto_fetch_next_attempt", timestamp = timestamp).into(),
        ));
    }
    if let Some(at) = state.last_success_at {
        let mut timestamp = String::new();
        format_datetime_into(&mut timestamp, at, format, timezone, show_timezone);
        items.push(ContextMenuItem::Label(
            crate::tr!("ctx.auto_fetch_last_success", timestamp = timestamp).into(),
        ));
    }
    items
}

pub(super) fn model(this: &PopoverHost) -> ContextMenuModel {
    let active_repo_id = this.active_repo_id();
    let repo_blocker = active_repo_id.is_none().then_some(OPEN_REPO_REASON);
    // Pull's own reason also covers bare repositories; the bare-action guard skips it.
    let actions = this
        .active_repo()
        .map(|repo| crate::view::BranchActions::new(repo, &this.state.large_file_settings));
    let pull_unavailable = actions
        .as_ref()
        .map_or(Some(OPEN_REPO_REASON), |actions| actions.pull_unavailable());
    let repo_id = active_repo_id.unwrap_or(RepoId(0));
    let upstream = actions.as_ref().and_then(|actions| actions.upstream());
    let pull_branch_unavailable = actions.as_ref().map_or(Some(OPEN_REPO_REASON), |actions| {
        actions.pull_branch_unavailable()
    });
    // Without a ready HEAD the entry is disabled, so the empty branch is never opened.
    let head_branch = this
        .active_repo()
        .and_then(|repo| repo.head_branch.ready().cloned())
        .unwrap_or_default();
    let pull_from_remote_branch = ContextMenuItem::Entry {
        label: crate::tr!("ui.pull_from_remote_branch_92b9e5"),
        icon: Some("icons/arrow_down.svg".into()),
        shortcut: Some("B".into()),
        disabled_reason: pull_branch_unavailable.map(Into::into),
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::pull_into_current_picker(repo_id, head_branch),
        }),
    };

    let pull_title = crate::tr!("ctx.pull");
    let mut model = ContextMenuModel::new(vec![
        ContextMenuItem::Header(super::action_menu_title(pull_title.as_ref(), upstream).into()),
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.pull_default_fcc00b"),
            icon: Some("icons/arrow_down.svg".into()),
            shortcut: None,
            disabled_reason: pull_unavailable.map(Into::into),
            action: Box::new(ContextMenuAction::Pull {
                repo_id,
                mode: PullMode::Default,
            }),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.pull_fast_forward_if_possible_6ae550"),
            icon: Some("icons/arrow_down.svg".into()),
            shortcut: Some("F".into()),
            disabled_reason: pull_unavailable.map(Into::into),
            action: Box::new(ContextMenuAction::Pull {
                repo_id,
                mode: PullMode::FastForwardIfPossible,
            }),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.pull_fast_forward_only_5ddf36"),
            icon: Some("icons/arrow_down.svg".into()),
            shortcut: Some("O".into()),
            disabled_reason: pull_unavailable.map(Into::into),
            action: Box::new(ContextMenuAction::Pull {
                repo_id,
                mode: PullMode::FastForwardOnly,
            }),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.pull_rebase_5c35b7"),
            icon: Some("icons/arrow_down.svg".into()),
            shortcut: Some("R".into()),
            disabled_reason: pull_unavailable.map(Into::into),
            action: Box::new(ContextMenuAction::Pull {
                repo_id,
                mode: PullMode::Rebase,
            }),
        },
    ]);
    model.items.push(pull_from_remote_branch);
    model.items.extend([
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.fetch_all_2b418c"),
            icon: Some("icons/arrow_down.svg".into()),
            shortcut: Some("A".into()),
            disabled_reason: repo_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::FetchAll { repo_id }),
        },
    ]);
    if let Some(repo) = this.active_repo() {
        model.items.extend(auto_fetch_status_items(
            this.state.remote_settings.auto_fetch.enabled,
            &repo.auto_fetch,
            this.date_time_format,
            this.timezone,
            this.show_timezone,
        ));
    }
    model.items.extend([
        ContextMenuItem::Entry {
            label: crate::tr!("ui.prune_merged_branches_0532fe"),
            icon: Some("icons/broom.svg".into()),
            shortcut: None,
            disabled_reason: repo_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::PruneMergedBranches { repo_id }),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.prune_local_tags_00574b"),
            icon: Some("icons/tag.svg".into()),
            shortcut: None,
            disabled_reason: repo_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::PruneLocalTags { repo_id }),
        },
    ]);
    model.items.extend(super::large_file::pull_items(
        &this.state,
        this.active_repo(),
    ));
    model
        .items
        .extend(super::annex::pull_items(&this.state, this.active_repo()));
    model
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_fetch_failure_description_is_single_line_without_losing_details() {
        let state = RepoAutoFetchState {
            last_success_at: None,
            status: AutoFetchStatus::Failed {
                at: std::time::UNIX_EPOCH,
                error: gitcomet_core::error::Error::new(gitcomet_core::error::ErrorKind::Backend(
                    "fatal: remote unavailable\r\nCheck access.\nRepository was not found.".into(),
                )),
            },
            ..RepoAutoFetchState::default()
        };
        let items =
            auto_fetch_status_items(true, &state, DateTimeFormat::YmdHm, Timezone::Utc, false);
        let ContextMenuItem::Description(reason) = &items[1] else {
            panic!("failure details should be a description");
        };
        assert_eq!(
            reason.as_ref(),
            "fatal: remote unavailable  Check access. Repository was not found."
        );
    }

    #[test]
    fn automatic_fetch_failure_keeps_the_last_success_visible() {
        let success = std::time::UNIX_EPOCH;
        let state = RepoAutoFetchState {
            last_success_at: Some(success),
            status: AutoFetchStatus::Failed {
                at: success + std::time::Duration::from_secs(1800),
                error: gitcomet_core::error::Error::new(gitcomet_core::error::ErrorKind::Backend(
                    "offline".into(),
                )),
            },
            ..RepoAutoFetchState::default()
        };
        let labels: Vec<_> =
            auto_fetch_status_items(true, &state, DateTimeFormat::YmdHm, Timezone::Utc, false)
                .into_iter()
                .map(|item| match item {
                    ContextMenuItem::Label(label) | ContextMenuItem::Description(label) => {
                        label.as_ref().to_owned()
                    }
                    _ => panic!("fetch status must be informational"),
                })
                .collect();
        assert_eq!(
            labels,
            [
                "Automatic fetch: Failed",
                "offline",
                "Last successful fetch: 1970-01-01 00:00",
            ]
        );
        assert_eq!(
            auto_fetch_status_text(false, &state),
            Some("Automatic fetch: Off")
        );
    }

    #[test]
    fn automatic_fetch_success_shows_only_the_last_successful_fetch() {
        let success = std::time::UNIX_EPOCH;
        let state = RepoAutoFetchState {
            last_success_at: Some(success),
            status: AutoFetchStatus::Succeeded { at: success },
            ..RepoAutoFetchState::default()
        };
        let items =
            auto_fetch_status_items(true, &state, DateTimeFormat::YmdHm, Timezone::Utc, false);
        let [ContextMenuItem::Label(label)] = items.as_slice() else {
            panic!("a succeeded fetch should show one row, got {}", items.len());
        };
        assert_eq!(label.as_ref(), "Last successful fetch: 1970-01-01 00:00");
    }

    #[test]
    fn automatic_fetch_failures_show_when_it_retries_or_what_waits_for_fetch_all() {
        let failed = AutoFetchStatus::Failed {
            at: std::time::UNIX_EPOCH,
            error: gitcomet_core::error::Error::new(gitcomet_core::error::ErrorKind::Backend(
                "offline".into(),
            )),
        };
        let rows = |state: &RepoAutoFetchState| -> Vec<String> {
            auto_fetch_status_items(true, state, DateTimeFormat::YmdHm, Timezone::Utc, false)
                .into_iter()
                .map(|item| match item {
                    ContextMenuItem::Label(label) | ContextMenuItem::Description(label) => {
                        label.as_ref().to_owned()
                    }
                    _ => panic!("fetch status must be informational"),
                })
                .collect()
        };
        let retrying = RepoAutoFetchState {
            status: failed.clone(),
            retry_at: Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(3600)),
            ..RepoAutoFetchState::default()
        };
        assert_eq!(
            rows(&retrying),
            [
                "Automatic fetch: Failed",
                "offline",
                "Next attempt: 1970-01-01 01:00"
            ]
        );
        let paused = RepoAutoFetchState {
            paused_remotes: vec!["origin".into(), "fork".into()],
            ..retrying
        };
        assert_eq!(
            rows(&paused),
            [
                "Automatic fetch: Failed",
                "offline",
                "Paused for origin, fork until Fetch all succeeds.",
            ]
        );
    }

    #[test]
    fn automatic_fetch_authentication_recovery_stays_visible_beside_the_truncated_reason() {
        let failure = gitcomet_core::error::GitFailure::new(
            "git fetch --all",
            gitcomet_core::error::GitFailureId::CommandFailed,
            Some(128),
            Vec::new(),
            Vec::new(),
            Some("authentication required".into()),
        )
        .with_auth_outcome(gitcomet_core::auth::AuthOutcome::NeedsInput(
            gitcomet_core::auth::AuthChallenge::from_prompt(
                gitcomet_core::auth::GitAuthKind::UsernamePassword,
                "Password for test remote:",
            ),
        ));
        let state = RepoAutoFetchState {
            last_success_at: None,
            status: AutoFetchStatus::Failed {
                at: std::time::UNIX_EPOCH,
                error: gitcomet_core::error::Error::new(gitcomet_core::error::ErrorKind::Git(
                    failure,
                )),
            },
            ..RepoAutoFetchState::default()
        };
        let items =
            auto_fetch_status_items(true, &state, DateTimeFormat::YmdHm, Timezone::Utc, false);
        let [
            ContextMenuItem::Label(status),
            ContextMenuItem::Description(reason),
            ContextMenuItem::Description(recovery),
        ] = items.as_slice()
        else {
            panic!("status, reason and authentication recovery should be separate rows");
        };
        assert_eq!(status.as_ref(), "Automatic fetch: Failed");
        assert_eq!(
            reason,
            &components::ContextMenuText::new("git fetch --all failed: authentication required")
                .max_lines(1)
                .tooltip_mode(components::TruncatedTextTooltipMode::FullTextIfTruncated)
        );
        assert_eq!(recovery.as_ref(), "Use Fetch all to sign in.");
    }
}
