use super::*;
use crate::kit::interaction as controls;

fn advanced_toggle(
    theme: AppTheme,
    expanded: bool,
    focus_handle: &FocusHandle,
    cx: &mut gpui::Context<PopoverHost>,
) -> gpui::Stateful<gpui::Div> {
    let scaled_px = super::popover_scaled_px_fn(cx);
    focusable_toggle_row(
        "submodule_add_advanced_toggle",
        "submodule_add_advanced_toggle",
        theme,
        focus_handle,
        cx,
    )
    .flex()
    .child(
        div()
            .debug_selector(|| "submodule_add_advanced_label".to_string())
            .text_size(theme.ui_text(14.0))
            .child(crate::tr!("ui.advanced_4d0647")),
    )
    .child(svg_icon(
        if expanded {
            "icons/chevron_up.svg"
        } else {
            "icons/chevron_down.svg"
        },
        theme.colors.foreground.secondary,
        scaled_px(12.0),
    ))
}

fn force_toggle(
    theme: AppTheme,
    enabled: bool,
    focus_handle: &FocusHandle,
    cx: &mut gpui::Context<PopoverHost>,
) -> gpui::Stateful<gpui::Div> {
    focusable_toggle_row(
        "submodule_add_force_toggle",
        "submodule_add_force_toggle",
        theme,
        focus_handle,
        cx,
    )
    .flex()
    .child(
        div()
            .text_size(theme.ui_text(14.0))
            .child(crate::tr!("ui.force_reuse_bypass_collision_checks_b69231")),
    )
    .child(
        div()
            .text_size(theme.ui_text(14.0))
            .text_color(if enabled {
                theme.colors.status.success.foreground
            } else {
                theme.colors.foreground.secondary
            })
            .child(if enabled { "On" } else { "Off" }),
    )
}

pub(super) fn panel(
    this: &mut PopoverHost,
    _repo_id: RepoId,
    cx: &mut gpui::Context<PopoverHost>,
) -> gpui::Div {
    let theme = AppTheme::current(cx);
    let advanced_expanded = this.submodule_add_advanced_expanded;
    let force_enabled = this.submodule_force_enabled;
    let disabled_reason = this.submodule_add_disabled_reason(cx);
    let scaled_px = super::popover_scaled_px_fn(cx);

    div()
        .flex()
        .flex_col()
        .w(scaled_px(640.0))
        .child(popover_title(theme, crate::tr!("ui.add_submodule_fdd901")))
        .child(super::popover_rule(theme))
        .child(input_label(theme, "URL"))
        .child(
            div()
                .px_2()
                .pb_1()
                .w_full()
                .min_w(px(0.0))
                .child(this.submodule_url_input.clone()),
        )
        .child(input_label(theme, crate::tr!("ui.path_relative_7cb1cd")))
        .child(
            div()
                .px_2()
                .pb_1()
                .w_full()
                .min_w(px(0.0))
                .child(this.submodule_path_input.clone()),
        )
        .child(input_label(theme, crate::tr!("ui.branch_optional_38d4dd")))
        .child(
            div()
                .px_2()
                .pb_1()
                .w_full()
                .min_w(px(0.0))
                .child(this.submodule_branch_input.clone()),
        )
        .child(
            advanced_toggle(
                theme,
                advanced_expanded,
                &this.submodule_advanced_focus_handle,
                cx,
            )
            .on_activate(false, controls::ControlActivation::Action, cx.listener(|this, _e: &ClickEvent, _w, cx| {
                this.submodule_add_advanced_expanded = !this.submodule_add_advanced_expanded;
                cx.notify();
            })),
        )
        .when(advanced_expanded, |this_panel| {
            this_panel
                .child(input_label(theme, crate::tr!("ui.logical_name_optional_84a40e")))
                .child(
                    div()
                        .px_2()
                        .pb_1()
                        .w_full()
                        .min_w(px(0.0))
                        .child(this.submodule_name_input.clone()),
                )
                .child(
                    force_toggle(
                        theme,
                        force_enabled,
                        &this.submodule_force_focus_handle,
                        cx,
                    )
                    .on_activate(false, controls::ControlActivation::Action, cx.listener(|this, _e: &ClickEvent, _w, cx| {
                        this.submodule_force_enabled = !this.submodule_force_enabled;
                        cx.notify();
                    })),
                )
                .child(
                    div()
                        .px_2()
                        .pb_1()
                        .text_size(theme.ui_text(12.0))
                        .text_color(theme.colors.foreground.secondary)
                        .child(
                            "Force reuses an existing local submodule git dir or bypasses Git's normal collision refusal.",
                        ),
                )
        })
        .child(super::popover_rule(theme))
        .child(
            super::prompt_footer_row()
                .child(
                    cancel_button("submodule_add_cancel", "submodule_add_cancel_hint", theme)
                        .focus_handle(this.submodule_focus.cancel.clone())
                        .on_click(theme, cx, |this, _e, window, cx| {
                            this.dismiss_prompt_popover(window, cx);
                        }),
                )
                .child(
                    components::Button::new("submodule_add_go", crate::tr!("ui.add_61cc55"))
                        .focus_handle(this.submodule_focus.submit.clone())
                        .disabled_reason(disabled_reason)
                        .separated_end_slot(super::hotkey_hint(
                            theme,
                            "submodule_add_go_hint",
                            "Enter",
                        ))
                        .style(components::ButtonStyle::Filled)
                        .on_click(theme, cx, |this, _e, _w, cx| {
                            this.submit_submodule_add(cx);
                        }),
                ),
        )
}
