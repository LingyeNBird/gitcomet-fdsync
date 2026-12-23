//! Internationalization (i18n) runtime backed by `rust-i18n`.

use gpui::SharedString;
use std::borrow::Cow;

const LANG_ENV: &str = "GITCOMET_LANG";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum UiLanguage {
    #[default]
    ZhCn,
    EnUs,
}

impl UiLanguage {
    pub const ALL: [Self; 2] = [Self::ZhCn, Self::EnUs];

    pub const fn code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::ZhCn => "简体中文",
            Self::EnUs => "English",
        }
    }

    pub const fn detail(self) -> &'static str {
        match self {
            Self::ZhCn => "Simplified Chinese",
            Self::EnUs => "English",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_lowercase().replace('_', "-");
        match normalized.as_str() {
            "zh" | "zh-cn" | "zh-hans" | "zh-sg" => Some(Self::ZhCn),
            "en" | "en-us" | "en-gb" => Some(Self::EnUs),
            _ => None,
        }
    }
}

/// Active UI language.
pub fn current_language() -> UiLanguage {
    let locale = rust_i18n::locale();
    UiLanguage::from_code(&locale).unwrap_or(UiLanguage::ZhCn)
}

/// Switch the active UI language process-wide.
pub fn set_language(lang: UiLanguage) {
    rust_i18n::set_locale(lang.code());
}

/// Initialize the UI language from `GITCOMET_LANG`, saved session, or default (`zh-CN`).
pub fn init_from_session() {
    if let Ok(env_lang) = std::env::var(LANG_ENV)
        && let Some(lang) = UiLanguage::from_code(&env_lang)
    {
        set_language(lang);
        return;
    }
    let saved = gitcomet_state::session::load().ui_language;
    let lang = saved
        .as_deref()
        .and_then(UiLanguage::from_code)
        .unwrap_or(UiLanguage::ZhCn);
    set_language(lang);
}

/// Convert a `rust_i18n::t!(...)` `Cow<'static, str>` into a GPUI `SharedString`
/// without allocating when borrowed.
#[inline]
pub fn to_shared(text: Cow<'static, str>) -> SharedString {
    match text {
        Cow::Borrowed(s) => SharedString::new_static(s),
        Cow::Owned(s) => SharedString::from(s),
    }
}

/// Translate a key into a GPUI `SharedString`.
#[macro_export]
macro_rules! tr {
    ($($tt:tt)*) => {
        $crate::i18n::to_shared(rust_i18n::t!($($tt)*))
    };
}

/// Translate a key into an owned `String`.
#[macro_export]
macro_rules! tr_string {
    ($($tt:tt)*) => {
        rust_i18n::t!($($tt)*).into_owned()
    };
}
