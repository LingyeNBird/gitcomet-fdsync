use super::*;

/// A stash's menu: its title, where and when it was made, then using it
/// (apply, pop, a branch from it), comparing and copying it, and dropping it.
pub(super) fn model(repo_id: RepoId, stash: &StashTarget) -> ContextMenuModel {
    let index = stash.index;
    let message = stash.key.message.as_ref();
    let parsed = gitcomet_core::domain::StashMessage::parse(message);
    let reference = format!("stash@{{{index}}}");
    let mut facts = vec![reference.clone()];
    facts.push(match parsed.branch {
        Some(branch) => format!("on {branch}"),
        None => "detached".to_owned(),
    });
    if let Some(at) = stash.key.created_at {
        let secs = at
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs() as i64);
        facts.push(crate::view::date_time::format_relative_time(
            secs,
            std::time::SystemTime::now(),
        ));
    }

    let mut items = vec![
        ContextMenuItem::Header(crate::tr!("ui.stash_82f2f5").into()),
        ContextMenuItem::Label(components::ContextMenuText::new(parsed.title()).max_lines(2)),
        ContextMenuItem::Description(facts.join(" · ").into()),
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.apply_stash_89036c"),
            icon: Some("icons/refresh.svg".into()),
            shortcut: Some("A".into()),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::Stash {
                purpose: StashPickerPurpose::Apply,
                repo_id,
                stash: stash.clone(),
            }),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.pop_stash_8e1033"),
            icon: Some("icons/arrow_up.svg".into()),
            shortcut: Some("P".into()),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::Stash {
                purpose: StashPickerPurpose::Pop,
                repo_id,
                stash: stash.clone(),
            }),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.create_branch_from_stash_e4b1ca"),
            icon: Some("icons/git_branch.svg".into()),
            shortcut: Some("B".into()),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::OpenPopover {
                kind: PopoverKind::StashBranchPrompt {
                    repo_id,
                    stash: stash.clone(),
                },
            }),
        },
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.compare_with_working_tree_f4ef0c"),
            icon: Some("icons/git_compare.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::CompareWithWorkingTree {
                repo_id,
                commit_id: stash.key.id.clone(),
                label: reference.clone(),
            }),
        },
        ContextMenuItem::Entry {
            label: ShaKind::Stash.label().into(),
            icon: Some("icons/copy.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ShaKind::Stash.action(stash.key.id.clone())),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.copy_message_26902e"),
            icon: Some("icons/copy.svg".into()),
            shortcut: None,
            disabled_reason: (message.is_empty())
                .then_some(crate::tr!("ui.this_stash_has_no_message_to_copy_b4e5d5")),
            action: Box::new(ContextMenuAction::copy_text(
                "Stash message",
                message.to_owned(),
            )),
        },
    ];
    let extension_slot = items.len();
    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.drop_stash_a173ce"),
        icon: Some("icons/trash.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::Stash {
            purpose: StashPickerPurpose::Drop,
            repo_id,
            stash: stash.clone(),
        }),
    });

    ContextMenuModel::new(items).with_extension_slot(extension_slot)
}
