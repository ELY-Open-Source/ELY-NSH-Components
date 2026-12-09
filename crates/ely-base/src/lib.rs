//! ELY base components 0001–0360: `nsh_base` behavior, the look from `style/tokens.json`.

pub mod adaptive;
pub mod motion;
mod size;
mod styled;
pub mod theme;
mod themes;
pub mod tokens;

use nsh_core::element::AssetFile;

pub use styled::{
    Button, ButtonElement, ButtonEvent, ButtonProps, ButtonVariant, HStack, HStackElement, HStackProps, button,
    h_stack,
};
pub use size::Size;
pub use theme::{ThemeInfo, Themes};

/// The fonts of `assets/fonts`, for the native module's `registry.assets(..)`.
pub fn assets() -> &'static [AssetFile] {
    nsh_core::element::assets!()
}
