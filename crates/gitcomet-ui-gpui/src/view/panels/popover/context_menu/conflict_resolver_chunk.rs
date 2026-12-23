use super::*;

fn conflict_source_icon(selected: bool, icon: &'static str) -> SharedString {
    if selected {
        "icons/check.svg".into()
    } else {
        icon.into()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn model(
    conflict_ix: usize,
    has_base: bool,
    is_three_way: bool,
    selected_choices: &[conflict_resolver::ConflictChoice],
    output_line_ix: Option<usize>,
    split_selection_rows: Option<usize>,
    join_previous_region: Option<ConflictResolverJoinTarget>,
    join_next_region: Option<ConflictResolverJoinTarget>,
    alignment_marked_columns: usize,
    has_manual_alignments: bool,
    output_is_protected: bool,
) -> ContextMenuModel {
    let mut items = vec![ContextMenuItem::Header(
        format!("Resolve chunk {}", conflict_ix.saturating_add(1)).into(),
    )];

    let output_blocker = output_is_protected
        .then_some("The existing worktree file is protected from being overwritten.");
    if is_three_way {
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.pick_a_base_30841a"),
            icon: Some(conflict_source_icon(
                selected_choices.contains(&conflict_resolver::ConflictChoice::Base),
                "icons/box.svg",
            )),
            shortcut: Some("A / Ctrl+1".into()),
            disabled_reason: output_blocker
                .or((!has_base).then_some("This conflict has no base version."))
                .map(Into::into),
            action: Box::new(ContextMenuAction::ConflictResolverPick {
                target: ResolverPickTarget::Chunk {
                    conflict_ix,
                    choice: conflict_resolver::ConflictChoice::Base,
                    output_line_ix,
                },
            }),
        });
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.pick_b_local_d56b7d"),
            icon: Some(conflict_source_icon(
                selected_choices.contains(&conflict_resolver::ConflictChoice::Ours),
                "icons/computer.svg",
            )),
            shortcut: Some("B / Ctrl+2".into()),
            disabled_reason: output_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::ConflictResolverPick {
                target: ResolverPickTarget::Chunk {
                    conflict_ix,
                    choice: conflict_resolver::ConflictChoice::Ours,
                    output_line_ix,
                },
            }),
        });
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.pick_c_remote_c4d5c0"),
            icon: Some(conflict_source_icon(
                selected_choices.contains(&conflict_resolver::ConflictChoice::Theirs),
                "icons/cloud.svg",
            )),
            shortcut: Some("C / Ctrl+3".into()),
            disabled_reason: output_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::ConflictResolverPick {
                target: ResolverPickTarget::Chunk {
                    conflict_ix,
                    choice: conflict_resolver::ConflictChoice::Theirs,
                    output_line_ix,
                },
            }),
        });
    } else {
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.pick_a_local_4427d5"),
            icon: Some(conflict_source_icon(
                selected_choices.contains(&conflict_resolver::ConflictChoice::Ours),
                "icons/computer.svg",
            )),
            shortcut: Some("A / Ctrl+1".into()),
            disabled_reason: output_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::ConflictResolverPick {
                target: ResolverPickTarget::Chunk {
                    conflict_ix,
                    choice: conflict_resolver::ConflictChoice::Ours,
                    output_line_ix,
                },
            }),
        });
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.pick_b_remote_19c2f8"),
            icon: Some(conflict_source_icon(
                selected_choices.contains(&conflict_resolver::ConflictChoice::Theirs),
                "icons/cloud.svg",
            )),
            shortcut: Some("B / Ctrl+2".into()),
            disabled_reason: output_blocker.map(Into::into),
            action: Box::new(ContextMenuAction::ConflictResolverPick {
                target: ResolverPickTarget::Chunk {
                    conflict_ix,
                    choice: conflict_resolver::ConflictChoice::Theirs,
                    output_line_ix,
                },
            }),
        });
    }

    items.push(ContextMenuItem::Entry {
        label: if is_three_way {
            "Keep both (B + C)".into()
        } else {
            "Keep both (A + B)".into()
        },
        icon: Some(conflict_source_icon(
            selected_choices.contains(&conflict_resolver::ConflictChoice::Both),
            "icons/copy.svg",
        )),
        shortcut: Some(if is_three_way {
            "D".into()
        } else {
            "C / Ctrl+3".into()
        }),
        disabled_reason: output_blocker.map(Into::into),
        action: Box::new(ContextMenuAction::ConflictResolverPick {
            target: ResolverPickTarget::Chunk {
                conflict_ix,
                choice: conflict_resolver::ConflictChoice::Both,
                output_line_ix,
            },
        }),
    });

    // Not gated on `selected_choices`: auto-solved regions can be resolved
    // without a plain choice, and un-resolving an unresolved chunk is a no-op.
    items.push(ContextMenuItem::Separator);
    items.push(ContextMenuItem::Entry {
        label: crate::tr!("ui.unresolve_5a0269"),
        icon: Some("icons/undo.svg".into()),
        shortcut: Some("U".into()),
        disabled_reason: output_blocker.map(Into::into),
        action: Box::new(ContextMenuAction::ConflictResolverUnresolve { conflict_ix }),
    });

    if split_selection_rows.is_some()
        || join_previous_region.is_some()
        || join_next_region.is_some()
    {
        items.push(ContextMenuItem::Separator);
    }
    if let Some(rows) = split_selection_rows {
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.split_selection_into_own_conflict_f68670"),
            icon: Some("icons/unlink.svg".into()),
            shortcut: Some(
                if rows == 1 {
                    "1 row".to_string()
                } else {
                    format!("{rows} rows")
                }
                .into(),
            ),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::ConflictResolverSplitSelection),
        });
    }
    for (label, target) in [
        ("Join with previous", join_previous_region),
        ("Join with next", join_next_region),
    ] {
        let Some(target) = target else { continue };
        items.push(ContextMenuItem::Entry {
            label: label.into(),
            icon: Some("icons/link.svg".into()),
            shortcut: None,
            disabled_reason: None,
            action: Box::new(ContextMenuAction::ConflictResolverJoinRegions { target }),
        });
    }
    if alignment_marked_columns > 0 || has_manual_alignments {
        items.push(ContextMenuItem::Separator);
    }
    if alignment_marked_columns > 0 {
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.align_marked_lines_c89b41"),
            icon: Some("icons/link.svg".into()),
            shortcut: Some("Ctrl+Y".into()),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::ConflictResolverAlignManually),
        });
    }
    if has_manual_alignments {
        items.push(ContextMenuItem::Entry {
            label: crate::tr!("ui.clear_manual_alignments_790a63"),
            icon: Some("icons/undo.svg".into()),
            shortcut: Some("Ctrl+Shift+Y".into()),
            disabled_reason: None,
            action: Box::new(ContextMenuAction::ConflictResolverClearManualAlignments),
        });
    }

    ContextMenuModel::new(items)
}

#[cfg(test)]
mod tests;
