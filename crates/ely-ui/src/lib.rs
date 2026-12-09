//! The `ely/ui` native module: every ELY component, the themes module and the fonts.

use nsh_core::prelude::*;

#[native_module("ely/ui")]
fn native(registry: &mut Registry) {
    registry
        .register::<ely_base::Button>()
        .register::<ely_base::ButtonGroup>()
        .register::<ely_base::CopyButton>()
        .register::<ely_base::DataTable>()
        .register::<ely_base::Dialog>()
        .register::<ely_base::Fader>()
        .register::<ely_base::HStack>()
        .register::<ely_base::HoldButton>()
        .register::<ely_base::Icon>()
        .register::<ely_base::IconButton>()
        .register::<ely_base::InlineEdit>()
        .register::<ely_base::InputAffix>()
        .register::<ely_base::KeyCap>()
        .register::<ely_base::Knob>()
        .register::<ely_base::LoadingButton>()
        .register::<ely_base::MaskedInput>()
        .register::<ely_base::Oscilloscope>()
        .register::<ely_base::OtpInput>()
        .register::<ely_base::PasswordField>()
        .register::<ely_base::SearchField>()
        .register::<ely_base::SplitButton>()
        .register::<ely_base::TagInput>()
        .register::<ely_base::Text>()
        .register::<ely_base::TextArea>()
        .register::<ely_base::TextField>()
        .register::<ely_base::ToggleButton>()
        .register::<ely_finance::OpenOrdersTable>()
        .register::<ely_finance::PositionCloseDialog>()
        .register::<ely_finance::TradingHotkeyBar>()
        .module::<ely_base::Themes>()
        .assets(ely_base::assets());
}
