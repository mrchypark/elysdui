pub mod catalogue;
pub(crate) mod catalogue_ext;
pub mod dashboard;
pub(crate) mod diagram;
pub(crate) mod input_settings;
pub mod profile;
pub(crate) mod property;
pub mod resolve;
pub mod runtime;

#[cfg(feature = "diagnostics")]
mod layout_observer;

use ely_gpui_component::theme::{Mode, Theme};
use gpui::App;

/// Call once after installing Ely and Kit assets, before opening the first window.
pub fn init(cx: &mut App) -> gpui::Result<()> {
    // Kit probes installed fonts during startup.
    ely_gpui_component::init(cx)?;
    gpui_kit::init(cx);
    Ok(())
}

/// Apply the same appearance using each library's own palette.
pub fn set_design_mode(mode: Mode, cx: &mut App) {
    use gpui_kit::component::theme::{Theme as KitTheme, ThemeMode};
    let kit_mode = match mode {
        Mode::Light => ThemeMode::Light,
        Mode::Dark => ThemeMode::Dark,
    };
    KitTheme::change(kit_mode, None, cx);
    Theme::set_mode_now(mode, cx);
}
