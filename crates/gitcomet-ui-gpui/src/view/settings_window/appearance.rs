//! The Appearance page: typography, theme tiles, and interface scale and
//! density. Split into one function per section to keep the unoptimized
//! render frame small.

use super::*;
use crate::kit::interaction::{self as controls, ControlInteractionExt as _};

impl SettingsWindowView {
    pub(super) fn appearance_card(
        &mut self,
        theme: AppTheme,
        cx: &mut gpui::Context<Self>,
    ) -> Stateful<gpui::Div> {
        let card = self.card("settings_window_appearance", crate::tr!("ui.appearance_41def7"), theme);
        let card = self.appearance_typography_rows(card, theme, cx);
        let card = self.appearance_theme_rows(card, theme, cx);
        self.appearance_interface_rows(card, theme, cx)
    }

    fn appearance_theme_rows(
        &mut self,
        card: Stateful<gpui::Div>,
        theme: AppTheme,
        cx: &mut gpui::Context<Self>,
    ) -> Stateful<gpui::Div> {
        let no_separator = gpui::rgba(0x00000000);
        // One read of the themes folder serves every lookup below.
        let themes = crate::theme::ThemeCatalog::load();
        card.child(self.subsection_heading("settings_window_appearance_theme", crate::tr!("ui.theme_a797e3"), theme))
            .child(self.app_theme_tile_grid(&themes, theme, cx))
            .children(self.workspace_theme_override_row(&themes, theme, cx))
            .child(
                self.detail_container("settings_window_theme_links_container", theme)
                    // Above the folder link, so a theme that is missing from the
                    // tiles is explained right next to the way to go and fix it.
                    .children(self.rejected_theme_rows(&themes.issues, theme))
                    .child(
                        self.link_row(
                            "settings_window_theme_custom_folder",
                            crate::tr!("ui.open_custom_theme_folder_1750d6"),
                            self.custom_theme_folder_detail(),
                            theme,
                        )
                        .on_activate(
                            false,
                            controls::ControlActivation::Action,
                            cx.listener(|this, _e: &ClickEvent, _window, cx| {
                                this.open_custom_theme_folder(cx);
                            }),
                        ),
                    )
                    .when_some(themes_guide_url(), |container, url| {
                        container.child(
                            self.link_row(
                                "settings_window_theme_guide",
                                crate::tr!("ui.theme_guide_8b8e66"),
                                url.clone().into(),
                                theme,
                            )
                            .border_color(no_separator)
                            .on_activate(
                                false,
                                controls::ControlActivation::Action,
                                move |_, _, cx| {
                                    crate::view::platform_open::open_url_later(&url, cx);
                                },
                            ),
                        )
                    }),
            )
    }

    fn appearance_interface_rows(
        &mut self,
        mut card: Stateful<gpui::Div>,
        theme: AppTheme,
        cx: &mut gpui::Context<Self>,
    ) -> Stateful<gpui::Div> {
        let ui_scale_row = self
            .summary_row(
                "settings_window_ui_scale",
                crate::tr!("ui.default_ui_scale_efec51"),
                ui_scale::label(self.default_ui_scale_percent).into(),
                self.expanded_section == Some(SettingsSection::UiScale),
                theme,
            )
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.toggle_section(SettingsSection::UiScale, cx);
                }),
            );

        let window_controls_row = self
            .summary_row(
                "settings_window_window_controls",
                crate::tr!("ui.window_controls_b56458"),
                self.window_controls_mode.label().into(),
                self.expanded_section == Some(SettingsSection::WindowControls),
                theme,
            )
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.toggle_section(SettingsSection::WindowControls, cx);
                }),
            );

        let group_worktree_tabs_row = self
            .toggle_row(
                "settings_window_group_worktree_tabs",
                crate::tr!("ui.group_worktree_tabs_ba7a0b"),
                self.group_worktree_tabs,
                theme,
            )
            .gitcomet_tooltip(
                theme,
                crate::tr!("ui.keep_open_worktrees_of_the_same_repo_00a3de"),
            )
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.set_group_worktree_tabs(!this.group_worktree_tabs, cx);
                }),
            );

        let repo_tab_close_button_row = self
            .toggle_row(
                "settings_window_show_repo_tab_close_button",
                crate::tr!("ui.show_close_button_on_tabs_209587"),
                self.show_repo_tab_close_button,
                theme,
            )
            .border_color(gpui::rgba(0x00000000))
            .gitcomet_tooltip(
                theme,
                "Hovered repository tabs show a close button.\nMiddle-click a tab or use its \
                 context menu to close it either way."
                    .into(),
            )
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.set_show_repo_tab_close_button(!this.show_repo_tab_close_button, cx);
                }),
            );

        let language_row = self
            .summary_row(
                "settings_window_ui_language",
                crate::tr!("common.language"),
                self.ui_language.label().into(),
                self.expanded_section == Some(SettingsSection::Language),
                theme,
            )
            .gitcomet_tooltip(theme, crate::tr!("common.language_tooltip"))
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.toggle_section(SettingsSection::Language, cx);
                }),
            );

        card = card.child(self.subsection_heading(
            "settings_window_appearance_interface",
            crate::tr!("ui.interface_7b4db7"),
            theme,
        ));
        card = card.child(language_row);
        if self.expanded_section == Some(SettingsSection::Language) {
            let options = crate::i18n::UiLanguage::ALL.map(|lang| {
                (
                    lang,
                    format!("settings_window_ui_language_{}", lang.code()),
                    lang.label(),
                    lang.detail(),
                )
            });
            card = card.child(self.choice_list(
                "settings_window_ui_language_container",
                options,
                self.ui_language,
                Self::set_ui_language,
                theme,
                cx,
            ));
        }
        card = card.child(ui_scale_row);
        if self.expanded_section == Some(SettingsSection::UiScale) {
            let mut detail = self.detail_container("settings_window_ui_scale_container", theme);
            for percent in ui_scale::UI_SCALE_PRESETS.iter().copied() {
                let detail_text = match percent {
                    80 | 90 => Some("Fit more on screen".into()),
                    110 | 125 | 150 => Some("Larger controls and text".into()),
                    _ => None,
                };
                detail = detail.child(
                    self.option_row(
                        format!("settings_window_ui_scale_{percent}"),
                        ui_scale::label(percent),
                        detail_text,
                        self.default_ui_scale_percent == percent,
                        theme,
                    )
                    .on_activate(
                        false,
                        controls::ControlActivation::Action,
                        cx.listener(move |this, _e: &ClickEvent, window, cx| {
                            this.set_ui_scale_percent(percent, window, cx);
                        }),
                    ),
                );
            }
            card = card.child(
                detail.child(
                    div()
                        .px_2()
                        .pb_1()
                        .text_size(theme.ui_text(12.0))
                        .text_color(theme.colors.foreground.secondary)
                        .child(
                            "New windows open at this scale. Zoom one window with Ctrl/Cmd +, -, \
                             and 0, or the zoom button in its status bar.",
                        ),
                ),
            );
        }

        card = card.child(self.density_control(cx));
        card = card.child(window_controls_row);
        if self.expanded_section == Some(SettingsSection::WindowControls) {
            let options =
                crate::kit::window_chrome::controls::WindowControlsMode::ALL.map(|mode| {
                    (
                        mode,
                        format!("settings_window_window_controls_{}", mode.key()),
                        mode.label(),
                        mode.detail(),
                    )
                });
            card = card.child(self.choice_list(
                "settings_window_window_controls_container",
                options,
                self.window_controls_mode,
                Self::set_window_controls_mode,
                theme,
                cx,
            ));
        }
        card.child(group_worktree_tabs_row)
            .child(repo_tab_close_button_row)
    }

    fn appearance_typography_rows(
        &mut self,
        mut card: Stateful<gpui::Div>,
        theme: AppTheme,
        cx: &mut gpui::Context<Self>,
    ) -> Stateful<gpui::Div> {
        let ui_font_row = self
            .summary_row(
                "settings_window_ui_font",
                crate::tr!("ui.ui_font_fd96ba"),
                crate::font_preferences::display_label(&self.ui_font_family).into(),
                self.expanded_section == Some(SettingsSection::UiFont),
                theme,
            )
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.toggle_section(SettingsSection::UiFont, cx);
                }),
            );

        let editor_font_row = self
            .summary_row(
                "settings_window_editor_font",
                crate::tr!("ui.editor_font_fbb861"),
                crate::font_preferences::display_label(&self.editor_font_family).into(),
                self.expanded_section == Some(SettingsSection::EditorFont),
                theme,
            )
            .on_activate(
                false,
                controls::ControlActivation::Action,
                cx.listener(|this, _e: &ClickEvent, _window, cx| {
                    this.toggle_section(SettingsSection::EditorFont, cx);
                }),
            );

        card = card.child(self.subsection_heading(
            "settings_window_appearance_typography",
            crate::tr!("ui.typography_f4beb9"),
            theme,
        ));
        card = card.child(ui_font_row);
        if self.expanded_section == Some(SettingsSection::UiFont) {
            let id = "settings_window_ui_font_list_container";
            let list = if self.font_pickers.ui_options.is_empty() {
                self.empty_dropdown_list(id, crate::tr!("ui.no_fonts_available_befd4b"), theme)
            } else {
                self.dropdown_list(
                    id,
                    "settings_window_ui_font_scrollbar",
                    &self.ui_font_scroll,
                    SettingsOptionLayout::SingleLine,
                    uniform_list(
                        "settings_window_ui_font_list",
                        self.font_pickers.ui_options.len(),
                        cx.processor(Self::render_ui_font_option_rows),
                    ),
                    theme,
                )
            };
            card = card
                .child(
                    div()
                        .px_2()
                        .pb_1()
                        .text_size(theme.ui_text(12.0))
                        .text_color(theme.colors.foreground.secondary)
                        .child(self.font_options_hint(self.ui_font_family.as_str())),
                )
                .child(list);
        }

        card = card.child(editor_font_row);
        if self.expanded_section == Some(SettingsSection::EditorFont) {
            let id = "settings_window_editor_font_list_container";
            let list = if self.font_pickers.editor_options.is_empty() {
                self.empty_dropdown_list(id, crate::tr!("ui.no_fonts_available_befd4b"), theme)
            } else {
                self.dropdown_list(
                    id,
                    "settings_window_editor_font_scrollbar",
                    &self.editor_font_scroll,
                    SettingsOptionLayout::SingleLine,
                    uniform_list(
                        "settings_window_editor_font_list",
                        self.font_pickers.editor_options.len(),
                        cx.processor(Self::render_editor_font_option_rows),
                    ),
                    theme,
                )
            };
            card = card
                .child(
                    div()
                        .px_2()
                        .pb_1()
                        .text_size(theme.ui_text(12.0))
                        .text_color(theme.colors.foreground.secondary)
                        .child(self.font_options_hint(self.editor_font_family.as_str())),
                )
                .child(list);
        }

        card = self
            .fallback_font_rows(card, theme, cx)
            .child(self.font_ligatures_row(theme, cx));
        card.child(self.font_size_controls(cx))
    }

    fn font_ligatures_row(
        &self,
        theme: AppTheme,
        cx: &mut gpui::Context<Self>,
    ) -> Stateful<gpui::Div> {
        self.toggle_row(
            "settings_window_use_font_ligatures",
            crate::tr!("ui.use_font_ligatures_98532c"),
            self.use_font_ligatures,
            theme,
        )
        .on_activate(
            false,
            controls::ControlActivation::Action,
            cx.listener(|this, _e: &ClickEvent, _window, cx| {
                this.set_use_font_ligatures(!this.use_font_ligatures, cx);
            }),
        )
    }
}
