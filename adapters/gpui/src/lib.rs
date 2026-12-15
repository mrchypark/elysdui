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
