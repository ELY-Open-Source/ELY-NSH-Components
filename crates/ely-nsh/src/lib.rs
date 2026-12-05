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
    knob::{Knob, KnobEvent, KnobProps, KnobVariant},
    oscilloscope::{Oscilloscope, OscilloscopeProps, OscilloscopeVariant},
    split_button::{SplitButton, SplitButtonEvent, SplitButtonProps, SplitButtonVariant},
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
        .register::<Knob>()
        .register::<Fader>()
        .register::<Oscilloscope>()
        .register::<Dialog>()
        .register::<DataTable>();
}
