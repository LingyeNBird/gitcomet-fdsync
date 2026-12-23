use super::*;

pub(super) fn model(
    _repo_id: RepoId,
    submodule_repo_path: &std::path::Path,
    target: &DiffTarget,
) -> ContextMenuModel {
    let label = match target {
        DiffTarget::WorkingTree { path, .. } => path.display().to_string(),
        DiffTarget::Commit { path, .. }
        | DiffTarget::CommitRange {
            path: Some(path), ..
        } => path.display().to_string(),
        DiffTarget::CommitRange { path: None, .. } => "Nested diff".to_string(),
    };
    ContextMenuModel::new(vec![
        ContextMenuItem::Header(crate::tr!("ui.submodule_diff_6f39c1").into()),
        ContextMenuItem::Label(label.into()),
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.open_in_submodule_tab_e97c2d"),
            icon: Some(crate::view::icons::SUBMODULE_ICON_PATH.into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::OpenSubmoduleDiffInTab {
                path: submodule_repo_path.to_path_buf(),
                target: target.clone(),
            }),
        },
    ])
}
