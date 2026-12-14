//! ELY base components 0001–0360: `nsh_base` behavior, the look from `style/tokens.json`.

pub mod adaptive;
pub mod behavior;
pub mod copy;
#[cfg(target_os = "linux")]
mod follow;
pub mod motion;
pub mod omarchy;
mod size;
mod styled;
pub mod theme;
mod themes;
pub mod tokens;

use nsh_core::element::AssetFile;

pub use copy::DomainCopy;
pub use nsh_base::{SelectItem, TreeItem};
pub use size::Size;
pub use styled::*;
pub use theme::{ThemeInfo, Themes};

/// The fonts of `assets/fonts`, for the native module's `registry.assets(..)`.
pub fn assets() -> &'static [AssetFile] {
    nsh_core::element::assets!()
}
