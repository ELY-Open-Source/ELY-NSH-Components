//! 1341 PitchShift: moving a sound up or down in pitch: semitones and cents on a double knob, the shift as a big figure, and keeping the voice's formants. (compose 39f40aa2)

use ely_nsh_base::{DualKnobEvent, SegmentDisplayVariant, Size, StackVariant, dual_knob, segment_display, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PitchShift`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PitchShiftProps {
    /// The shift in semitones, -24 to 24.
    #[prop(default)]
    pub semitones: Prop<f32>,
    /// The fine shift in cents, -50 to 50.
    #[prop(default)]
    pub cents: Prop<f32>,
    /// Formants are kept.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// LED or LCD figure.
    #[prop(default)]
    pub variant: Prop<PitchShiftVariant>,
}

/// The looks of [`PitchShift`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PitchShiftVariant {
    /// An LED figure.
    #[default]
    Led,
    /// An LCD figure.
    Lcd,
}

/// What a [`PitchShift`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PitchShiftEvent {
    /// The shift moved.
    #[args(semitones, cents)]
    Change(f32, f32),
    /// Keeping formants was switched.
    #[args(on)]
    Formant(bool),
}

/// moving a sound up or down in pitch: semitones and cents on a double knob, the shift as a big figure, and keeping the voice's formants.
#[component]
pub fn PitchShift(props: PitchShiftProps, cx: Scope<PitchShiftEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shift = signal((props.semitones.get_untracked(), props.cents.get_untracked()));
            let figure = move || { let (s, c) = shift.get(); SharedString::from(format!("{:.0}.{:02.0}", s, c.abs())) };
            stack().variant(StackVariant::Row)
                .child(
                    dual_knob().labels(split(copy::PS_RINGS())).outer(Prop::bind(move || (shift.get().0 + 24.0) / 48.0)).inner(Prop::bind(move || (shift.get().1 + 50.0) / 100.0)).size(Size::Small)
                        .on_change(move |e: &DualKnobEvent| { let DualKnobEvent::Change(k, v) = e; shift.update(|s| if *k == 0 { s.0 = (v * 48.0 - 24.0).round() } else { s.1 = (v * 100.0 - 50.0).round() }); let (a, b) = shift.get(); cx.emit(PitchShiftEvent::Change(a, b)) })
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segment_display().label(copy::PS_SHIFT()).value(Prop::bind(figure)).unit(copy::PS_UNIT()).places(6).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { PitchShiftVariant::Led => SegmentDisplayVariant::Led, PitchShiftVariant::Lcd => SegmentDisplayVariant::Lcd }))
                        )
                        .child(
                            switch().label(copy::PS_FORMANT()).hint(copy::PS_FORMANT_HINT()).on(copy::PS_ON()).off(copy::PS_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(PitchShiftEvent::Formant(*v)))
                        )
                )
        })
    })
}
