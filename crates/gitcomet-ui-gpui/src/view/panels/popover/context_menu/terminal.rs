use super::*;

pub(super) fn model(
    repo_id: RepoId,
    session_seq: u64,
    context: TerminalMenuContext,
    cx: &gpui::Context<PopoverHost>,
) -> ContextMenuModel {
    let clipboard_has_text = crate::clipboard::read_text(cx).is_some_and(|text| !text.is_empty());
    let command = |command| {
        Box::new(ContextMenuAction::TerminalCommand {
            repo_id,
            session_seq,
            command,
        })
    };

    ContextMenuModel::new(vec![
        ContextMenuItem::Entry {
            label: crate::tr!("ui.copy_af74f7"),
            icon: None,
            shortcut: Some(terminal_copy_shortcut().into()),
            disabled_reason: (!context.has_selection)
                .then_some(crate::tr!("ui.select_text_in_the_terminal_first_26871e")),
            action: command(gitcomet_ui_terminal::TerminalCommand::Copy),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.paste_db2483"),
            icon: None,
            shortcut: Some(terminal_paste_shortcut().into()),
            disabled_reason: if !context.connected {
                Some("The terminal is disconnected.".into())
            } else {
                (!clipboard_has_text).then_some(crate::tr!("ui.the_clipboard_contains_no_text_1428ab"))
            },
            action: command(gitcomet_ui_terminal::TerminalCommand::Paste),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.select_all_86a599"),
            icon: None,
            shortcut: Some(terminal_select_all_shortcut().into()),
            disabled_reason: (!context.has_buffer)
                .then_some(crate::tr!("ui.there_is_no_active_terminal_buffer_ecd8e9")),
            action: command(gitcomet_ui_terminal::TerminalCommand::SelectAll),
        },
        ContextMenuItem::Separator,
        ContextMenuItem::Entry {
            label: crate::tr!("ui.clear_screen_and_scrollback_83fccc"),
            icon: None,
            shortcut: None,
            disabled_reason: (!context.has_buffer)
                .then_some(crate::tr!("ui.there_is_no_active_terminal_buffer_ecd8e9")),
            action: command(gitcomet_ui_terminal::TerminalCommand::ClearScreenAndScrollback),
        },
        ContextMenuItem::Entry {
            label: crate::tr!("ui.open_in_external_terminal_61258d"),
            icon: None,
            shortcut: None,
            disabled_reason: (!context.has_session)
                .then_some(crate::tr!("ui.start_a_terminal_session_first_0db51f")),
            action: Box::new(ContextMenuAction::TerminalOpenExternal {
                repo_id,
                session_seq,
            }),
        },
    ])
}

fn terminal_copy_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd+C"
    } else {
        "Ctrl+Shift+C"
    }
}

fn terminal_paste_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd+V"
    } else {
        "Ctrl+Shift+V"
    }
}

fn terminal_select_all_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd+A"
    } else {
        "Ctrl+Shift+A"
    }
}
