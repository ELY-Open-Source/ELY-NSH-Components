//! The `ely/ui` native module: every ELY component, the themes module and the fonts.

use nsh_core::prelude::*;

#[native_module("ely/ui")]
fn native(registry: &mut Registry) {
    registry
        .register::<ely_base::Button>()
        .register::<ely_base::HStack>()
        .register::<ely_finance::TradingHotkeyBar>()
        .module::<ely_base::Themes>()
        .assets(ely_base::assets());
}
