use super::*;

pub(super) fn model(
    this: &PopoverHost,
    repo_id: RepoId,
    section: BranchSection,
) -> ContextMenuModel {
    let pins = this.pinned_branch_count(repo_id, section);
    let repo = this.state.repos.iter().find(|repo| repo.id == repo_id);
    let git_flow = repo
        .filter(|_| section == BranchSection::Local)
        .map(super::git_flow::section_entry);
    let header: SharedString = match section {
        BranchSection::Local => crate::tr!("ctx.local_section"),
        BranchSection::Remote => crate::tr!("ctx.remote_section"),
    };
    let mut items = vec![ContextMenuItem::Header(header.into())];
    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.switch_branch_693400"),
        icon: Some("icons/git_branch.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover {
            kind: PopoverKind::BranchPicker {
                purpose: BranchPickerPurpose::Checkout,
            },
        }),
    });

    // What the section lists is added from its header: a branch off the
    // checked-out one, or a remote.
    let (add_label, add_prompt) = match section {
        BranchSection::Local => (
            crate::tr!("ctx.add_branch"),
            PopoverKind::CreateBranchFromRefPrompt {
                repo_id,
                target: super::branch_group::current_branch_target(this, repo_id),
                source_selectable: true,
                name_prefix: String::new(),
            },
        ),
        BranchSection::Remote => (
            crate::tr!("ctx.add_remote"),
            PopoverKind::remote(repo_id, RemotePopoverKind::AddPrompt),
        ),
    };
    items.push(ContextMenuItem::Entry {
        label: add_label,
        icon: Some("icons/plus.svg".into()),
        shortcut: None,
        disabled_reason: None,
        action: Box::new(ContextMenuAction::OpenPopover { kind: add_prompt }),
    });

    if section == BranchSection::Remote {
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.fetch_all_2b418c"),
            icon: Some("icons/arrow_down.svg".into()),
            shortcut: Some("F".into()),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::FetchAll { repo_id }),
        });
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.prune_merged_branches_0532fe"),
            icon: Some("icons/broom.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::PruneMergedBranches { repo_id }),
        });
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.prune_local_tags_00574b"),
            icon: Some("icons/tag.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::PruneLocalTags { repo_id }),
        });
    }

    if let Some(entry) = git_flow {
        items.push(ContextMenuItem::Separator);
        items.push(entry);
    }

    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: match section {
            BranchSection::Local => crate::tr!("ctx.unpin_all_local", count = pins),
            BranchSection::Remote => crate::tr!("ctx.unpin_all_remote", count = pins),
        },
        icon: Some("icons/pin.svg".into()),
        shortcut: None,
        disabled_reason: (pins == 0)
            .then_some(crate::tr!("ui.there_are_no_pinned_branches_in_this_c7eec1")),
        action: Box::new(ContextMenuAction::UnpinAllBranches { repo_id, section }),
    });
    ContextMenuModel::new(items)
}
