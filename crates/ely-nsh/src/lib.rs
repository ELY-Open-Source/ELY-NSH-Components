//! ELY NSH Components: an industrial, minimal component library for Native Shell.

pub mod headless;
pub mod style;

pub use style::{
    fader::{Fader, FaderEvent, FaderProps, FaderVariant},
    knob::{Knob, KnobEvent, KnobProps, KnobVariant},
    oscilloscope::{Oscilloscope, OscilloscopeProps, OscilloscopeVariant},
};

use nsh_core::prelude::*;

#[native_module("ely-nsh")]
fn native(registry: &mut Registry) {
    registry
        .register::<Knob>()
        .register::<Fader>()
        .register::<Oscilloscope>();
}
