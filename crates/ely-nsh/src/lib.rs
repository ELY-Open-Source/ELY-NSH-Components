//! ELY NSH Components: an industrial, minimal component library for Native Shell.

#[cfg(test)]
mod acceptance;
mod alias;
pub mod headless;
pub mod omarchy;
pub mod style;

pub use style::{
    data_table::{DataTable, DataTableEvent, DataTableProps, DataTableVariant},
    dialog::{Dialog, DialogEvent, DialogProps, DialogVariant},
    fader::{Fader, FaderEvent, FaderProps, FaderVariant},
    knob::{Knob, KnobEvent, KnobProps, KnobVariant},
    oscilloscope::{Oscilloscope, OscilloscopeProps, OscilloscopeVariant},
    themes::Themes,
};

use nsh_core::prelude::*;

#[native_module("ely-nsh")]
fn native(registry: &mut Registry) {
    registry
        .assets(assets!())
        .setup(style::themes::setup)
        .module::<Themes>()
        .register::<Knob>()
        .register::<Fader>()
        .register::<Oscilloscope>()
        .register::<Dialog>()
        .register::<DataTable>();
}
