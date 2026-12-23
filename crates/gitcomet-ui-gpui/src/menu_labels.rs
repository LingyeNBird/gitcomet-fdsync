pub(crate) const OPEN_REPOSITORY: &str = "Open repository";
pub(crate) const CLONE_REPOSITORY: &str = "Clone repository";
pub(crate) const INITIALIZE_REPOSITORY: &str = "Initialize repository";
pub(crate) const SWITCH_REPOSITORY: &str = "Switch Repository";
pub(crate) const OPEN_WORKSPACE: &str = "Open Workspace";
pub(crate) const COMMAND_PALETTE: &str = "Command Palette";
pub(crate) const GLOBAL_SETTINGS: &str = "Global Settings";
pub(crate) const OPEN_GLOBAL_SETTINGS: &str = "Open Global Settings";
pub(crate) const REPOSITORY_SETTINGS: &str = "Repository Settings";
pub(crate) const OPEN_IN_CODE_EDITOR: &str = "Open in code editor";
pub(crate) const APPLY_PATCH: &str = "Apply patch";
pub(crate) const CHECK_FOR_UPDATES: &str = "Check for updates";
pub(crate) const OPEN_IN_FILE_EXPLORER: &str = "Open in file explorer";
pub(crate) const OPEN_REMOTE_IN_BROWSER: &str = "Open remote in web browser";

pub(crate) fn tr_menu_label(label: &str) -> gpui::SharedString {
    match label {
        OPEN_REPOSITORY => crate::tr!("core_tables.menu_open_repository"),
        CLONE_REPOSITORY => crate::tr!("core_tables.menu_clone_repository"),
        INITIALIZE_REPOSITORY => crate::tr!("core_tables.menu_initialize_repository"),
        SWITCH_REPOSITORY => crate::tr!("core_tables.menu_switch_repository"),
        OPEN_WORKSPACE => crate::tr!("core_tables.menu_open_workspace"),
        COMMAND_PALETTE => crate::tr!("core_tables.menu_command_palette"),
        GLOBAL_SETTINGS => crate::tr!("core_tables.menu_global_settings"),
        OPEN_GLOBAL_SETTINGS => crate::tr!("core_tables.menu_open_global_settings"),
        REPOSITORY_SETTINGS => crate::tr!("core_tables.menu_repository_settings"),
        OPEN_IN_CODE_EDITOR => crate::tr!("core_tables.menu_open_in_code_editor"),
        APPLY_PATCH => crate::tr!("core_tables.menu_apply_patch"),
        CHECK_FOR_UPDATES => crate::tr!("core_tables.menu_check_for_updates"),
        OPEN_IN_FILE_EXPLORER => crate::tr!("core_tables.menu_open_in_file_explorer"),
        OPEN_REMOTE_IN_BROWSER => crate::tr!("core_tables.menu_open_remote_in_browser"),
        "Zoom In" => crate::tr!("core_tables.menu_zoom_in"),
        "Zoom Out" => crate::tr!("core_tables.menu_zoom_out"),
        "Reset Zoom" => crate::tr!("core_tables.menu_reset_zoom"),
        "Reflog" => crate::tr!("core_tables.menu_reflog"),
        "Install desktop integration" => crate::tr!("core_tables.menu_install_desktop"),
        "Close Window" => crate::tr!("core_tables.menu_close_window"),
        "Quit" => crate::tr!("core_tables.menu_quit"),
        other => gpui::SharedString::from(other.to_owned()),
    }
}
