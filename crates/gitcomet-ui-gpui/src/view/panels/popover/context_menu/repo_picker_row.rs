//! The menu a repository row in the repository picker opens on right-click.
//!
//! Close kin to [`super::repo_tab`], which is the same repository's menu on its
//! tab. This one adds the two things only the picker can do — pinning a
//! repository to the top of the list, and forgetting a closed one — and offers
//! the rest for a repository that is not open at all.

use super::*;

fn workspace_model(
    host: &PopoverHost,
    workspace_id: gitcomet_state::session::WorkspaceId,
) -> ContextMenuModel {
    let Some(workspace) = host
        .cached_workspaces
        .iter()
        .find(|workspace| workspace.id == workspace_id)
    else {
        return ContextMenuModel::new(Vec::new());
    };
    ContextMenuModel::new(vec![
        ContextMenuItem::Header(workspace.display_name().into()),
        ContextMenuItem::Entry {
            label: crate::tr!("ui.activate_92ef08"),
            // Same icon as a repository row's Activate.
            icon: Some("icons/check.svg".into()),
            shortcut: None,
            // This window already is that workspace.
            disabled_reason: (host.cached_workspace_id == Some(workspace_id))
                .then_some(crate::tr!("ui.this_workspace_is_already_active_d78232")),
            action: Box::new(ContextMenuAction::ActivateWorkspace { workspace_id }),
        },
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.workspace_settings_d90ec0"),
            icon: Some("icons/cog.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::OpenSettings(
                SettingsDestination::Workspace(workspace_id),
            )),
        },
        // Destructive last, as on repository rows; the trash icon makes it red.
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.delete_workspace_bc2cf9"),
            icon: Some("icons/trash.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::DeleteWorkspace { workspace_id }),
        },
    ])
}

pub(super) fn model(host: &PopoverHost, entry: &repo_picker::RepoPickerEntry) -> ContextMenuModel {
    if let repo_picker::RepoPickerEntry::Workspace(id) = entry {
        return workspace_model(host, *id);
    }

    let workdir = entry.workdir(host);
    let pinned = workdir
        .as_ref()
        .is_some_and(|path| host.cached_pinned_repos.iter().any(|pin| pin == path));

    let mut items = Vec::new();
    if let Some(workdir) = workdir.clone() {
        items.push(if pinned {
            ContextMenuItem::Entry {
                label: crate::tr!("ui.unpin_repository_1491ce"),
                icon: Some("icons/pin.svg".into()),
                shortcut: None,
                disabled_reason: None,
                action: Box::new(ContextMenuAction::UnpinRepository { path: workdir }),
            }
        } else {
            ContextMenuItem::Entry {
                label: crate::tr!("ui.pin_repository_041fd4"),
                icon: Some("icons/pin.svg".into()),
                shortcut: None,
                disabled_reason: None,
                action: Box::new(ContextMenuAction::PinRepository { path: workdir }),
            }
        });
        items.push(ContextMenuItem::Separator);
    }

    match entry {
        repo_picker::RepoPickerEntry::Workspace(_) => {}
        repo_picker::RepoPickerEntry::Open(repo_id) => items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.activate_92ef08"),
            icon: Some("icons/check.svg".into()),
            shortcut: None,
            // The active repository cannot be activated again — a row menu
            // never offers a no-op.
            disabled_reason: (host.state.active_repo == Some(*repo_id))
                .then_some(crate::tr!("ui.this_repository_is_already_active_724a79")),
            action: Box::new(ContextMenuAction::ActivateRepo { repo_id: *repo_id }),
        }),
        // Same wording and icon as the "+" menu's Open repository, which is the
        // other way into this action.
        repo_picker::RepoPickerEntry::Closed(path) => items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.open_repository_47d70b"),
            icon: Some("icons/disk.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::OpenRepo { path: path.clone() }),
        }),
    }

    if let Some(workdir) = workdir.clone() {
        items.push(ContextMenuItem::Separator);
        let provisional = match entry {
            repo_picker::RepoPickerEntry::Open(id) => host
                .state
                .repos
                .iter()
                .any(|repo| repo.id == *id && repo.is_provisional_external_drop_open()),
            repo_picker::RepoPickerEntry::Closed(_)
            | repo_picker::RepoPickerEntry::Workspace(_) => false,
        };
        items.extend(super::repo_tab::location_and_settings(
            &workdir,
            provisional,
        ));
        if host.external_editor_available() {
            items.push(ContextMenuItem::Entry {
                label: crate::tr!("ui.open_in_code_editor_b5f8a1"),
                icon: Some("icons/open_external.svg".into()),
                shortcut: None,
                disabled_reason: None,
                action: Box::new(ContextMenuAction::OpenInCodeEditor {
                    repo_id: None,
                    path: workdir.clone(),
                }),
            });
        }
        items.push(ContextMenuItem::Entry {
            // A repository has only its workdir, so there is no relative
            // counterpart to pair this with — but it is named the same way as
            // the file menus' entry so the app has one vocabulary for the
            // action.
            label: crate::tr!("ui.copy_absolute_path_b96d42"),
            icon: Some("icons/copy.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::copy_text(
                "Absolute path",
                workdir.display().to_string(),
            )),
        });
    }

    // A pin is what keeps a closed repository listed, so forgetting it while it
    // is pinned would leave the row exactly where it was — the pinned closed row
    // is the one case with nothing to put here at all.
    let last_action = match entry {
        repo_picker::RepoPickerEntry::Workspace(_) => None,
        repo_picker::RepoPickerEntry::Open(repo_id) => Some(ContextMenuItem::Entry {
            label: crate::tr!("ui.close_repository_c799e6"),
            icon: Some("icons/repo_tab_close.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::CloseRepo { repo_id: *repo_id }),
        }),
        repo_picker::RepoPickerEntry::Closed(_) if pinned => None,
        repo_picker::RepoPickerEntry::Closed(path) => Some(ContextMenuItem::Entry {
            label: crate::tr!("ui.remove_from_recently_closed_2a372a"),
            icon: Some("icons/repo_tab_close.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::ForgetRecentRepository { path: path.clone() }),
        }),
    };
    if let Some(action) = last_action {
        items.push(ContextMenuItem::Separator);
        items.push(action);
    }

    ContextMenuModel::new(items)
}
