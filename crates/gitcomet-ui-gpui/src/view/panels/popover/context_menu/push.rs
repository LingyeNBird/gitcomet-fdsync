use super::*;

pub(super) fn model(this: &PopoverHost) -> ContextMenuModel {
    let repo_id = this.active_repo_id();
    let repo = this.active_repo();
    let actions =
        repo.map(|repo| crate::view::BranchActions::new(repo, &this.state.large_file_settings));
    let push_unavailable = actions.as_ref().map_or(Some(OPEN_REPO_REASON), |actions| {
        actions.push().unavailable_reason()
    });
    let force_push_blocker: Option<SharedString> =
        actions.as_ref().map_or(Some(OPEN_REPO_REASON.into()), |actions| {
            (!actions.has_live_upstream()).then(|| crate::tr!("ctx.force_push_requires_upstream"))
        });
    let repo_id = repo_id.unwrap_or(RepoId(0));
    let upstream = actions.as_ref().and_then(|actions| actions.upstream());
    let unavailable: Option<SharedString> = actions
        .as_ref()
        .map_or(Some(crate::tr!("ctx.no_repo_open")), |actions| {
            actions.tag_push_unavailable().map(Into::into)
        });
    let force_push_label = if this
        .state
        .repos
        .iter()
        .find(|repo| repo.id == repo_id)
        .and_then(|repo| repo.pending.force_push_lease.as_ref())
        .is_some()
    {
        crate::tr!("ctx.force_push_published_amend")
    } else {
        crate::tr!("ctx.force_push_with_lease")
    };

    let push_title = crate::tr!("ctx.push");
    let mut model = ContextMenuModel::new(vec![
        ContextMenuItem::Header(super::action_menu_title(push_title.as_ref(), upstream).into()),
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.push_8f7f57"),
            icon: Some("icons/arrow_up.svg".into()),
            shortcut: None,
            disabled_reason: push_unavailable.map(Into::into),
            action: Box::new(ContextMenuAction::Push { repo_id }),
        },
    ]);
    for mode in gitcomet_core::tag_push::TagPushMode::ALL {
        let request = actions
            .as_ref()
            .and_then(|actions| actions.tag_request(mode));
        let preview = repo
            .zip(request.as_ref())
            .and_then(|(repo, request)| super::super::tag_push::preview(repo, request));
        let mode_label = super::super::tag_push::mode_label(mode);
        let label = if request.is_some() {
            format!(
                "{} · {}",
                mode_label,
                super::super::tag_push::summary(preview)
            )
        } else {
            mode_label.to_string()
        };
        let ix = model.items.len();
        model.items.push(ContextMenuItem::Entry {
            label: label.into(),
            icon: Some("icons/tag.svg".into()),
            shortcut: None,
            disabled_reason: unavailable.clone(),
            action: Box::new(ContextMenuAction::PushWithTags { repo_id, mode }),
        });
        if let Some(request) = request.as_ref() {
            model
                .entry_tooltips
                .insert(ix, super::super::tag_push::tooltip(request, preview).into());
        }
    }
    model.items.extend(super::large_file::push_items(
        &this.state,
        repo,
        upstream.map(|upstream| upstream.remote.as_str()),
    ));
    model
        .items
        .extend(super::annex::push_items(&this.state, repo));
    // Last, and fenced off: the one entry here that rewrites published history
    // should not sit under a cursor aimed at the ordinary pushes above it.
    model.items.push(ContextMenuItem::Separator);
    model.items.push(ContextMenuItem::Entry {
        label: force_push_label,
        icon: Some("icons/warning.svg".into()),
        shortcut: Some("F".into()),
        disabled_reason: force_push_blocker,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::ForcePushConfirm { repo_id },
        }),
    });
    model
}
