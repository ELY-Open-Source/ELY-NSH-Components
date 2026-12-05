//! ELY NSH Components: an industrial, minimal component library for Native Shell.

pub mod headless;
pub mod style;

pub use style::{
    data_table::{DataTable, DataTableEvent, DataTableProps, DataTableVariant},
    dialog::{Dialog, DialogEvent, DialogProps, DialogVariant},
    fader::{Fader, FaderEvent, FaderProps, FaderVariant},
    knob::{Knob, KnobEvent, KnobProps, KnobVariant},
    oscilloscope::{Oscilloscope, OscilloscopeProps, OscilloscopeVariant},
};

use nsh_core::prelude::*;

#[native_module("ely-nsh")]
fn native(registry: &mut Registry) {
    registry
        .assets(assets!())
        .register::<Knob>()
        .register::<Fader>()
        .register::<Oscilloscope>()
        .register::<Dialog>()
        .register::<DataTable>();
}
