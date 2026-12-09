//! The `ely/ui` native module: every ELY component, the themes module and the fonts.

use nsh_core::prelude::*;

#[native_module("ely/ui")]
fn native(registry: &mut Registry) {
    registry
        .register::<ely_base::Button>()
        .register::<ely_base::DataTable>()
        .register::<ely_base::Dialog>()
        .register::<ely_base::Fader>()
        .register::<ely_base::HStack>()
        .register::<ely_base::Knob>()
        .register::<ely_base::Oscilloscope>()
        .register::<ely_base::Text>()
        .register::<ely_finance::OpenOrdersTable>()
        .register::<ely_finance::PositionCloseDialog>()
        .register::<ely_finance::TradingHotkeyBar>()
        .module::<ely_base::Themes>()
        .assets(ely_base::assets());
}
