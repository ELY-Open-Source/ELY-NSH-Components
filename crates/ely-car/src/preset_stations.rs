//! 1655 PresetStations: saved stations on sixteen pads under bank keys, a press tunes to it. (compose eaaaed5c)

use ely_nsh_base::{PadGridEvent, PadGridVariant, pad_grid};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PresetStations`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PresetStationsProps {
    /// The sixteen stations of the bank shown.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Rubber or ink pads.
    #[prop(default)]
    pub variant: Prop<PresetStationsVariant>,
}

/// The looks of [`PresetStations`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PresetStationsVariant {
    /// Rubber pads.
    #[default]
    Rubber,
    /// Ink pads.
    Ink,
}

/// What a [`PresetStations`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PresetStationsEvent {
    /// A pad was pressed.
    #[args(pad, bank)]
    Tune(u32, u32),
    /// Another bank was chosen.
    #[args(bank)]
    Bank(u32),
}

/// saved stations on sixteen pads under bank keys, a press tunes to it.
#[component]
pub fn PresetStations(props: PresetStationsProps, cx: Scope<PresetStationsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            pad_grid().label(copy::PS_LABEL()).pads(props.stations).banks(split(copy::PS_BANKS())).labels(split(copy::PS_WORDS()))
                .variant(Prop::bind(move || match props.variant.get() { PresetStationsVariant::Rubber => PadGridVariant::Rubber, PresetStationsVariant::Ink => PadGridVariant::Ink }))
                .on_hit(move |e: &PadGridEvent| { if let PadGridEvent::Hit(p, b) = e { cx.emit(PresetStationsEvent::Tune(*p, *b)) } })
                .on_bank(move |b: &u32| cx.emit(PresetStationsEvent::Bank(*b)))
        })
    })
}
