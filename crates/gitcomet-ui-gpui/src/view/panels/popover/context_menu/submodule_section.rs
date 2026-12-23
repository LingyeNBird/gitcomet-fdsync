use super::*;

pub(super) fn model(repo_id: RepoId) -> ContextMenuModel {
    let mut items = vec![ContextMenuItem::Header(crate::tr!("ui.submodules_12d390").into())];
    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.add_submodule_fdd901"),
        icon: Some("icons/plus.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::submodule(repo_id, SubmodulePopoverKind::AddPrompt),
        }),
    });
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.update_submodules_d5ad66"),
        icon: Some("icons/refresh.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::UpdateSubmodules { repo_id }),
    });
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.open_submodule_b45598"),
        icon: Some(crate::view::icons::SUBMODULE_ICON_PATH.into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::submodule(repo_id, SubmodulePopoverKind::OpenPicker),
        }),
    });
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.remove_submodule_10bb9d"),
        icon: Some("icons/trash.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::submodule(repo_id, SubmodulePopoverKind::RemovePicker),
        }),
    });

    ContextMenuModel::new(items)
}
