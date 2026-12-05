//! ELY NSH Components: an industrial, minimal component library for Native Shell.

#[cfg(test)]
mod acceptance;
mod alias;
mod copy;
pub mod headless;
pub mod omarchy;
pub mod style;

pub use style::{
    button::{Button, ButtonEvent, ButtonProps, ButtonVariant, KeyCap, LinkButton, LoadingButton},
    button_group::{ButtonGroup, ButtonGroupProps, ButtonGroupVariant, GroupAxis},
    copy_button::{CopyButton, CopyButtonEvent, CopyButtonProps, CopyButtonVariant},
    data_table::{DataTable, DataTableEvent, DataTableProps, DataTableVariant},
    dialog::{Dialog, DialogEvent, DialogProps, DialogVariant},
    fader::{Fader, FaderEvent, FaderProps, FaderVariant},
    glyph::Glyph,
    hold_button::{HoldButton, HoldButtonEvent, HoldButtonProps, HoldButtonVariant},
    icon_button::{
        CloseButton, FloatingActionButton, IconButton, IconButtonEvent, IconButtonProps,
        IconButtonVariant,
    },
    inline_edit::{InlineEdit, InlineEditEvent, InlineEditProps, InlineEditVariant},
    knob::{Knob, KnobEvent, KnobProps, KnobVariant},
    masked_input::{MaskedInput, MaskedInputEvent, MaskedInputProps, MaskedInputVariant},
    oscilloscope::{Oscilloscope, OscilloscopeProps, OscilloscopeVariant},
    otp_input::{OtpInput, OtpInputEvent, OtpInputProps, OtpInputVariant, PinInput},
    split_button::{SplitButton, SplitButtonEvent, SplitButtonProps, SplitButtonVariant},
    tag_input::{TagInput, TagInputEvent, TagInputProps, TagInputVariant},
    text_area::{AutoGrowInput, TextArea, TextAreaEvent, TextAreaProps, TextAreaVariant},
    text_field::{
        EmailField, InputAffix, PasswordField, PhoneField, SearchField, TextField, TextFieldEvent,
        TextFieldProps, TextFieldVariant, UrlField,
    },
    themes::Themes,
    toggle_button::{ToggleButton, ToggleButtonEvent, ToggleButtonProps, ToggleButtonVariant},
};

use nsh_core::prelude::*;

#[native_module("ely-nsh")]
fn native(registry: &mut Registry) {
    registry
        .assets(assets!())
        .setup(style::themes::setup)
        .module::<Themes>()
        .register::<Button>()
        .register::<IconButton>()
        .register::<ToggleButton>()
        .register::<ButtonGroup>()
        .register::<SplitButton>()
        .register::<LinkButton>()
        .register::<FloatingActionButton>()
        .register::<CopyButton>()
        .register::<HoldButton>()
        .register::<LoadingButton>()
        .register::<KeyCap>()
        .register::<CloseButton>()
        .register::<TextField>()
        .register::<PasswordField>()
        .register::<SearchField>()
        .register::<EmailField>()
        .register::<PhoneField>()
        .register::<UrlField>()
        .register::<InputAffix>()
        .register::<TextArea>()
        .register::<AutoGrowInput>()
        .register::<OtpInput>()
        .register::<PinInput>()
        .register::<MaskedInput>()
        .register::<InlineEdit>()
        .register::<TagInput>()
        .register::<Knob>()
        .register::<Fader>()
        .register::<Oscilloscope>()
        .register::<Dialog>()
        .register::<DataTable>();
}
