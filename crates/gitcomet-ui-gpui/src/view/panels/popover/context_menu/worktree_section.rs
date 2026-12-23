use super::*;

pub(super) fn model(repo_id: RepoId) -> ContextMenuModel {
    let mut items = vec![ContextMenuItem::Header(crate::tr!("ui.worktrees_70a2c1").into())];
    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.add_worktree_d9dee3"),
        icon: Some("icons/plus.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::worktree(repo_id, WorktreePopoverKind::AddPrompt),
        }),
    });
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.refresh_worktrees_f5578e"),
        icon: Some("icons/refresh.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::LoadWorktrees { repo_id }),
    });
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.open_worktree_fd1579"),
        icon: Some("icons/open_external.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::worktree(repo_id, WorktreePopoverKind::OpenPicker),
        }),
    });
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.remove_worktree_1f3657"),
        icon: Some("icons/trash.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::worktree(repo_id, WorktreePopoverKind::RemovePicker),
        }),
    });

    ContextMenuModel::new(items)
}
