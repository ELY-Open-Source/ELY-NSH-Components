//! 1325 ArpPattern: an arpeggiator: mode, rate, octaves, gate and latch on its panel, and a keyboard to hold the notes it plays. (compose 39f40aa2)

use ely_nsh_base::{ArpeggiatorPanelVariant, Size, StackVariant, TextVariant, arpeggiator_panel, keyboard, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArpPattern`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArpPatternProps {
    /// The up, down, up-down and random mode names.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// The note rates, slowest first.
    #[prop(default)]
    pub rates: Prop<Vec<SharedString>>,
    /// The mode, the rate, the octave count 1 to 4, and the gate 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// Panel or ink.
    #[prop(default)]
    pub variant: Prop<ArpPatternVariant>,
}

/// The looks of [`ArpPattern`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArpPatternVariant {
    /// A panel.
    #[default]
    Panel,
    /// Ink.
    Ink,
}

/// What a [`ArpPattern`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArpPatternEvent {
    /// Another mode was chosen.
    #[args(mode)]
    Mode(u32),
    /// Another rate was chosen.
    #[args(rate)]
    Rate(u32),
    /// Latch was switched.
    #[args(on)]
    Latch(bool),
    /// A key was held or let go.
    #[args(pitch, down)]
    Hold(u32, bool),
}

/// an arpeggiator: mode, rate, octaves, gate and latch on its panel, and a keyboard to hold the notes it plays.
#[component]
pub fn ArpPattern(props: ArpPatternProps, cx: Scope<ArpPatternEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let held = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    arpeggiator_panel().label(copy::AR_PANEL()).modes(props.modes).rates(props.rates).values(props.values).labels(split(copy::AR_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ArpPatternVariant::Panel => ArpeggiatorPanelVariant::Panel, ArpPatternVariant::Ink => ArpeggiatorPanelVariant::Ink }))
                        .on_mode(move |i: &u32| cx.emit(ArpPatternEvent::Mode(*i)))
                        .on_rate(move |i: &u32| cx.emit(ArpPatternEvent::Rate(*i)))
                        .on_latch(move |v: &bool| cx.emit(ArpPatternEvent::Latch(*v)))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::AR_HELD().replace("{n}", &held.get().to_string()))))
                )
                .child(
                    keyboard().label(copy::AR_KEYS()).value(3).labels(split(copy::AR_KEY_WORDS())).size(Size::Small)
                        .on_note_on(move |n: &u32| { held.update(|h| *h += 1); cx.emit(ArpPatternEvent::Hold(*n, true)) })
                        .on_note_off(move |n: &u32| { held.update(|h| *h = h.saturating_sub(1)); cx.emit(ArpPatternEvent::Hold(*n, false)) })
                )
        })
    })
}
