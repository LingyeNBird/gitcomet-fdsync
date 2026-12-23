use super::*;
use crate::view::branch_sidebar;
use gitcomet_state::history_filter::HistoryFilterMsg;

/// Context menu for a `/`-prefix group row in the branch tree (`feat/`).
///
/// The branch tree's answer to the file explorer's folder menu: tree controls
/// for the group itself, focusing the history on the whole folder, plus the two
/// operations that only make sense on a whole folder of branches — seeding a new
/// branch inside it, and clearing it out.
pub(super) fn model(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
    collapsed: bool,
) -> ContextMenuModel {
    let (member_count, deletable_count) = member_counts(this, repo_id, section, remote, path);
    let filtered = this.active_branch_filter().is_some();
    let collapse_key = match section {
        BranchSection::Local => branch_sidebar::local_group_storage_key(path),
        BranchSection::Remote => {
            branch_sidebar::remote_group_storage_key(remote.unwrap_or_default(), path)
        }
    };
    // What the group is called in prose: `origin/feat/` for a remote group so
    // the entries cannot be mistaken for the identically named local one.
    let group_label = match (section, remote) {
        (BranchSection::Remote, Some(remote)) => format!("{remote}/{path}/"),
        _ => format!("{path}/"),
    };

    let mut items = vec![ContextMenuItem::Header(group_label.clone().into())];
    // A count, not a path: one line, cut at its end.
    items.push(ContextMenuItem::Label(
        components::ContextMenuText::single_line_with_tooltip(if filtered {
            format!("{} matching the filter", branch_count_label(member_count))
        } else {
            branch_count_label(member_count)
        }),
    ));
    items.push(ContextMenuItem::Separator);

    let pinned = this.is_sidebar_item_pinned(repo_id, &collapse_key);
    items.push(ContextMenuItem::Entry {
        label: if pinned {
            crate::tr!("ctx.unpin_group")
        } else {
            crate::tr!("ctx.pin_group")
        },
        icon: Some("icons/pin.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::ToggleSidebarPin {
            repo_id,
            key: collapse_key.clone(),
        }),
    });

    items.push(ContextMenuItem::Entry {
        label: if collapsed {
            crate::tr!("ctx.expand")
        } else {
            crate::tr!("ctx.collapse")
        },
        icon: Some(
            if collapsed {
                "icons/chevron_down.svg"
            } else {
                "icons/chevron_up.svg"
            }
            .into(),
        ),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::SetSidebarCollapseKey {
            collapse_key: collapse_key.clone().into(),
            collapsed: !collapsed,
        }),
    });
    for (label, icon, collapsed) in [
        (crate::tr!("ctx.expand_all_under"), "icons/chevron_down.svg", false),
        (crate::tr!("ctx.collapse_all_under"), "icons/chevron_up.svg", true),
    ] {
        items.push(ContextMenuItem::Entry {
            label,
            icon: Some(icon.into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::SetBranchGroupCollapsedRecursive {
                section,
                remote: remote.map(ToOwned::to_owned),
                path: path.to_owned(),
                collapsed,
            }),
        });
    }

    // Focus sits with the other view-shaping entries, above the actions that
    // change the repository.
    items.extend(focus_entries(this, repo_id, section, remote, path));

    // A remote group holds remote-tracking refs, which cannot be created
    // locally — so this is a local-only offer.
    if section == BranchSection::Local {
        items.push(ContextMenuItem::Separator);
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ctx.create_branch_in", group = group_label.as_str()),
            icon: Some("icons/plus.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::OpenPopover {
                kind: PopoverKind::CreateBranchFromRefPrompt {
                    repo_id,
                    target: current_branch_target(this, repo_id),
                    source_selectable: true,
                    name_prefix: format!("{path}/"),
                },
            }),
        });
        if let Some(entry) = super::git_flow::folder_start_entry(this, repo_id, path) {
            items.push(entry);
        }
    }

    // While a filter is live the group shows only its matches, so the entry
    // says so rather than implying it covers the whole group.
    items.push(ContextMenuItem::Separator);
    items.push(delete_group_entry(
        repo_id,
        section,
        remote,
        path,
        group_label,
        deletable_count,
        filtered,
    ));
    ContextMenuModel::new(items)
}

fn delete_group_entry(
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
    group_label: String,
    deletable_count: usize,
    filtered: bool,
) -> ContextMenuItem {
    let count_label = if filtered {
        format!("{} matching", branch_count_label(deletable_count))
    } else {
        branch_count_label(deletable_count)
    };

    ContextMenuItem::Entry {
        label: crate::tr!(
            "ctx.delete_group_in",
            count = count_label.as_str(),
            group = group_label.as_str()
        ),
        icon: Some("icons/trash.svg".into()),
        shortcut: None,
        disabled_reason: (deletable_count == 0)
            .then_some(crate::tr!("ui.no_branches_can_be_deleted_here_the_88d9ec")),
        // Resolved when the entry is activated rather than baked in here: this
        // model is rebuilt on every repaint of the open menu, and materialising
        // a few hundred branch names per frame to render one count is waste.
        // The confirm still freezes the list it is handed.
        action: Box::new(ContextMenuAction::ConfirmDeleteBranchGroup {
            repo_id,
            section,
            remote: remote.map(ToOwned::to_owned),
            path: path.to_owned(),
            group_label,
        }),
    }
}

/// "Focus group" and "Stop focusing group", each when it would change
/// something; a partly focused group offers both.
fn focus_entries(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
) -> Vec<ContextMenuItem> {
    let focus_state = this
        .state
        .repos
        .iter()
        .find(|repo| repo.id == repo_id)
        .map(|repo| {
            branch_sidebar::group_focus_state(repo, &this.branch_search, section, remote, path)
        })
        .unwrap_or_default();
    let mut items = Vec::new();
    if focus_state.members > 0 {
        items.push(ContextMenuItem::Separator);
        for (label, icon, focused, offered) in [
            (
                "Focus group",
                "icons/eye.svg",
                true,
                focus_state.focused < focus_state.members,
            ),
            (
                "Stop focusing group",
                "icons/eye_off.svg",
                false,
                focus_state.focused > 0,
            ),
        ] {
            if !offered {
                continue;
            }
            items.push(ContextMenuItem::Entry {
                label: label.into(),
                icon: Some(icon.into()),
                shortcut: None,
                disabled_reason: None,
                // Resolved on activation, like the group delete: the member list
                // is only needed once, not on every repaint of the open menu.
                action: Box::new(ContextMenuAction::SetBranchGroupFocus {
                    repo_id,
                    section,
                    remote: remote.map(ToOwned::to_owned),
                    path: path.to_owned(),
                    focused,
                }),
            });
        }
    }
    items
}

fn branch_count_label(count: usize) -> String {
    format!(
        "{count} {}",
        gitcomet_state::name_summary::branch_noun(count)
    )
}

/// The members the group row is showing; see
/// [`branch_sidebar::for_each_group_member`].
fn for_each_member(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
    visit: impl FnMut(&str),
) {
    if let Some(repo) = this.state.repos.iter().find(|repo| repo.id == repo_id) {
        branch_sidebar::for_each_group_member(
            repo,
            &this.branch_search,
            section,
            remote,
            path,
            visit,
        );
    }
}

/// Whether a member is one the batch delete may touch.
///
/// The checked-out branch cannot be deleted, so including it would promise
/// something the delete cannot do. A remote group has no such constraint: the
/// local HEAD says nothing about a remote-tracking ref.
fn is_deletable(section: BranchSection, name: &str, current_branch: Option<&str>) -> bool {
    section == BranchSection::Remote || Some(name) != current_branch
}

/// `(members, deletable)` in one walk.
///
/// Both numbers go into the same menu model, and that model is rebuilt on every
/// repaint while the menu is open — walking a few thousand branch names twice
/// per frame to render two counts is the waste this module already avoids for
/// the name list.
fn member_counts(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
) -> (usize, usize) {
    let current_branch = current_branch_name(this, repo_id);
    let (mut members, mut deletable) = (0, 0);
    for_each_member(this, repo_id, section, remote, path, |name| {
        members += 1;
        if is_deletable(section, name, current_branch) {
            deletable += 1;
        }
    });
    (members, deletable)
}

/// The member list the delete confirmation acts on, resolved once when the
/// entry is activated.
pub(super) fn deletable_branches(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
) -> Vec<String> {
    let current_branch = current_branch_name(this, repo_id);
    let mut names = Vec::new();
    for_each_member(this, repo_id, section, remote, path, |name| {
        if is_deletable(section, name, current_branch) {
            names.push(name.to_owned());
        }
    });
    names
}

/// Resolve the group at activation so a changed filter or a closed repository
/// cannot send a stale list of branches to the history.
pub(super) fn set_focus(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
    remote: Option<&str>,
    path: &str,
    focused: bool,
) {
    let Some(repo) = this.state.repos.iter().find(|repo| repo.id == repo_id) else {
        return;
    };
    let targets =
        branch_sidebar::group_focus_targets(repo, &this.branch_search, section, remote, path);
    if !targets.is_empty() {
        this.store.dispatch(HistoryFilterMsg::FocusRefs {
            repo_id,
            targets,
            focused,
        });
    }
}

fn current_branch_name(this: &PopoverHost, repo_id: RepoId) -> Option<&str> {
    this.state
        .repos
        .iter()
        .find(|repo| repo.id == repo_id)
        .and_then(|repo| match &repo.head_branch {
            Loadable::Ready(head) if !head.is_empty() && head != "HEAD" => Some(head.as_str()),
            _ => None,
        })
}

/// What a branch created from the branch list should branch off: the
/// checked-out branch, or `HEAD` when detached.
pub(super) fn current_branch_target(this: &PopoverHost, repo_id: RepoId) -> String {
    current_branch_name(this, repo_id)
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| "HEAD".to_string())
}
