use super::*;

/// The Stashes header's menu: stash the working tree's changes, pick a stash
/// to apply, pop or drop, and reload the list. Each entry that cannot run says
/// why.
pub(super) fn model(this: &PopoverHost, repo_id: RepoId) -> ContextMenuModel {
    let repo = this.state.repos.iter().find(|repo| repo.id == repo_id);
    // Unknown until loaded, and then not worth blocking on.
    let has_changes = repo
        .and_then(|repo| repo.status.ready())
        .is_none_or(|status| !status.staged.is_empty() || !status.unstaged.is_empty());
    let has_stashes = repo
        .and_then(|repo| repo.stashes.ready())
        .is_none_or(|stashes| !stashes.is_empty());
    let picker =
        |label: &str, icon: &str, shortcut: Option<&str>, purpose| ContextMenuItem::Entry {
            label: label.to_owned().into(),
            icon: Some(icon.to_owned().into()),
            shortcut: shortcut.map(|key| key.to_owned().into()),
            disabled_reason: (!has_stashes).then_some(crate::tr!("ui.no_stashes_d748ef")),
            action: Box::new(ContextMenuAction::OpenPopover {
                kind: PopoverKind::StashPickerPrompt { repo_id, purpose },
            }),
        };
    let mut items = vec![
        ContextMenuItem::Header(crate::tr!("ui.stashes_96df4d").into()),
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.stash_changes_c747d7"),
            icon: Some("icons/plus.svg".into()),
            shortcut: Some("S".into()),
            disabled_reason: (!has_changes).then_some(crate::tr!("ui.no_changes_to_stash_277f9e")),
            action: Box::new(ContextMenuAction::OpenPopover {
                kind: PopoverKind::stash_all(),
            }),
        },
    ];
    for (label, icon, shortcut, purpose) in [
        (
            "Apply stash",
            "icons/refresh.svg",
            Some("A"),
            StashPickerPurpose::Apply,
        ),
        (
            "Pop stash",
            "icons/arrow_up.svg",
            Some("P"),
            StashPickerPurpose::Pop,
        ),
    ] {
        items.push(picker(label, icon, shortcut, purpose));
    }
    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.refresh_stashes_c53d6f"),
        icon: Some("icons/refresh.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::LoadStashes { repo_id }),
    });
    items.push(ContextMenuItem::Separator);
    items.push(picker(
        "Drop stash",
        "icons/trash.svg",
        None,
        StashPickerPurpose::Drop,
    ));

    ContextMenuModel::new(items)
}
