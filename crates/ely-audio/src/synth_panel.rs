//! 1311 SynthPanel: a synth's front panel: the patch name on a small screen, a knob per main control with its name, and a keyboard to play it. (compose 39f40aa2)

use ely_nsh_base::{KeyboardVariant, LcdReadoutVariant, SilkscreenLabelVariant, Size, StackVariant, keyboard, knob, lcd_readout, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SynthPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SynthPanelProps {
    /// The patch name.
    #[prop(default)]
    pub patch: Prop<SharedString>,
    /// The main controls' names.
    #[prop(default)]
    pub controls: Prop<Vec<SharedString>>,
    /// Each control's value, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The keyboard's lowest octave, 0 to 8.
    #[prop(default)]
    pub octave: Prop<u32>,
    /// Paper or ink keys.
    #[prop(default)]
    pub variant: Prop<SynthPanelVariant>,
}

/// The looks of [`SynthPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SynthPanelVariant {
    /// Paper keys.
    #[default]
    Paper,
    /// Ink keys.
    Ink,
}

/// What a [`SynthPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SynthPanelEvent {
    /// A knob moved.
    #[args(control, value)]
    Change(u32, f32),
    /// A key went down or up.
    #[args(pitch, down)]
    Note(u32, bool),
}

/// a synth's front panel: the patch name on a small screen, a knob per main control with its name, and a keyboard to play it.
#[component]
pub fn SynthPanel(props: SynthPanelProps, cx: Scope<SynthPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let knobs = dynamic(move || stack().variant(StackVariant::Row).children(props.controls.get().into_iter().enumerate().map(move |(i, c)| { let i = i as u32;
                stack().variant(StackVariant::Column)
                    .child(knob().label(c.clone()).value(props.values.with(|v| v.get(i as usize).copied().unwrap_or(0.0))).min(0.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(SynthPanelEvent::Change(i, *v))))
                    .child(silkscreen_label().text(c).variant(SilkscreenLabelVariant::Boxed).size(Size::Small)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    lcd_readout().label(copy::SY_SCREEN()).lines(Prop::bind(move || vec![props.patch.get(), SharedString::from(copy::SY_READY())])).labels(split(copy::SY_WORDS())).variant(LcdReadoutVariant::Backlit).size(Size::Small)
                )
                .child(
                    knobs
                )
                .child(
                    keyboard().label(copy::SY_KEYS()).value(props.octave).labels(split(copy::SY_KEY_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SynthPanelVariant::Paper => KeyboardVariant::Paper, SynthPanelVariant::Ink => KeyboardVariant::Ink }))
                        .on_note_on(move |n: &u32| cx.emit(SynthPanelEvent::Note(*n, true)))
                        .on_note_off(move |n: &u32| cx.emit(SynthPanelEvent::Note(*n, false)))
                )
        })
    })
}
