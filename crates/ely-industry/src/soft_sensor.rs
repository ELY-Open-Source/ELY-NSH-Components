//! 2293 SoftSensor: a soft sensor: its inferred value now, its past estimates plotted against the lab's results, and when the last lab sample came. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, MonoReadoutVariant, StackVariant, caption, mono_readout, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SoftSensor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SoftSensorProps {
    /// What it infers.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The value inferred now.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Each past pair: series, lab result, estimate.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// When the last lab sample came.
    #[prop(default)]
    pub sampled: Prop<SharedString>,
    /// Lcd or frame readout.
    #[prop(default)]
    pub variant: Prop<SoftSensorVariant>,
}

/// The looks of [`SoftSensor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SoftSensorVariant {
    /// An LCD readout.
    #[default]
    Lcd,
    /// A framed readout.
    Frame,
}

/// a soft sensor: its inferred value now, its past estimates plotted against the lab's results, and when the last lab sample came.
#[component]
pub fn SoftSensor(props: SoftSensorProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    mono_readout().label(props.name).value(props.value).unit(props.unit).places(6u32)
                        .variant(Prop::bind(move || match props.variant.get() { SoftSensorVariant::Lcd => MonoReadoutVariant::Lcd, SoftSensorVariant::Frame => MonoReadoutVariant::Frame }))
                )
                .child(
                    scatter_chart().label(copy::SN_FIT()).series(split(copy::SN_SERIES())).points(props.points).units(split(copy::SN_AXES()))
                )
                .child(
                    caption().index(copy::SN_LAB()).text(props.sampled).variant(CaptionVariant::Note)
                )
        })
    })
}
