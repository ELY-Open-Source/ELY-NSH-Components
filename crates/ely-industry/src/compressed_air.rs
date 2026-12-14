//! 2281 CompressedAir: the compressed air system: header pressure on a dial, each compressor running or idle with its load, and the leak loss estimated. (compose 0b56c0d9)

use ely_nsh_base::{AnalogGaugeVariant, CalloutVariant, ProgressBarVariant, Size, StackVariant, StatusDotVariant, analog_gauge, callout, progress_bar, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompressedAir`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompressedAirProps {
    /// Header pressure in bar.
    #[prop(default)]
    pub pressure: Prop<f32>,
    /// Each compressor.
    #[prop(default)]
    pub compressors: Prop<Vec<SharedString>>,
    /// Each compressor's load, 0 to 100 percent.
    #[prop(default)]
    pub loads: Prop<Vec<f64>>,
    /// The leak loss estimated.
    #[prop(default)]
    pub leak: Prop<SharedString>,
    /// Panel or ink dial.
    #[prop(default)]
    pub variant: Prop<CompressedAirVariant>,
}

/// The looks of [`CompressedAir`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompressedAirVariant {
    /// A panel dial.
    #[default]
    Panel,
    /// An ink dial.
    Ink,
}

/// the compressed air system: header pressure on a dial, each compressor running or idle with its load, and the leak loss estimated.
#[component]
pub fn CompressedAir(props: CompressedAirProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    analog_gauge().label(copy::CX_HEADER()).value(props.pressure).min(0.0).max(10.0).labels(split(copy::CX_DIAL()))
                        .variant(Prop::bind(move || match props.variant.get() { CompressedAirVariant::Panel => AnalogGaugeVariant::Panel, CompressedAirVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Column).children(props.compressors.get().into_iter().enumerate().map(move |(i, c)| { let load = props.loads.with(|l| l.get(i).copied().unwrap_or(0.0));
                        stack().variant(StackVariant::Row)
                        .child(status_dot().label(if load > 0.0 { copy::CX_RUNNING() } else { copy::CX_IDLE() }).variant(if load > 0.0 { StatusDotVariant::Online } else { StatusDotVariant::Idle }).size(Size::Small))
                        .child(progress_bar().label(c).value(load).format(copy::CX_LOAD()).variant(ProgressBarVariant::Scan).size(Size::Small)).into_element() }).collect::<Vec<_>>()))
                )
                .child(
                    callout().title(copy::CX_LEAK()).body(props.leak).variant(CalloutVariant::Note)
                )
        })
    })
}
