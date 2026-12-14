//! 2009 RadioStationCard: a radio station: its frequency in an LCD window, the name and what is on scrolling in dot matrix, the signal bars and a power key. (compose 91068e5b)

use ely_nsh_base::{DotMatrixDisplayVariant, MonoReadoutVariant, SignalBarsVariant, Size, StackVariant, dot_matrix_display, mono_readout, power_toggle, signal_bars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RadioStationCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RadioStationCardProps {
    /// The frequency.
    #[prop(default)]
    pub frequency: Prop<SharedString>,
    /// FM, AM or DAB.
    #[prop(default)]
    pub band: Prop<SharedString>,
    /// The name and what is on.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The signal, 0 to 4.
    #[prop(default)]
    pub signal: Prop<u32>,
    /// Ink or paper dots.
    #[prop(default)]
    pub variant: Prop<RadioStationCardVariant>,
}

/// The looks of [`RadioStationCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RadioStationCardVariant {
    /// Ink dots.
    #[default]
    Ink,
    /// Paper dots.
    Paper,
}

/// What a [`RadioStationCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RadioStationCardEvent {
    /// The station was turned on or off.
    #[args(on)]
    Play(bool),
}

/// a radio station: its frequency in an LCD window, the name and what is on scrolling in dot matrix, the signal bars and a power key.
#[component]
pub fn RadioStationCard(props: RadioStationCardProps, cx: Scope<RadioStationCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::RS_FREQUENCY()).value(props.frequency).unit(props.band).places(6u32).variant(MonoReadoutVariant::Lcd)
                        )
                        .child(
                            signal_bars().label(copy::RS_SIGNAL()).value(props.signal).total(4u32).labels(split(copy::RS_SIGNAL_WORDS())).variant(SignalBarsVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    dot_matrix_display().label(copy::RS_NOW()).messages(props.lines).value(0u32)
                        .variant(Prop::bind(move || match props.variant.get() { RadioStationCardVariant::Ink => DotMatrixDisplayVariant::Ink, RadioStationCardVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    power_toggle().label(copy::RS_POWER()).on(copy::RS_ON()).off(copy::RS_OFF()).size(Size::Small)
                        .on_change(move |v: &bool| cx.emit(RadioStationCardEvent::Play(*v)))
                )
        })
    })
}
