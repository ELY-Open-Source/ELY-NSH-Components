//! 1313 FilterSection: the synth's filter: the type and response curve with cutoff and resonance, the envelope amount, and key tracking on or off. (compose 39f40aa2)

use ely_nsh_base::{FilterCurveEvent, FilterCurveVariant, Size, StackVariant, filter_curve, knob, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FilterSection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FilterSectionProps {
    /// The filter types: low pass, high pass, band pass, notch.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// The type in use.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// The cutoff and the resonance, each 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<f32>>,
    /// The envelope amount, -1 to 1.
    #[prop(default)]
    pub amount: Prop<f32>,
    /// Key tracking is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// Outline or inverse screen.
    #[prop(default)]
    pub variant: Prop<FilterSectionVariant>,
}

/// The looks of [`FilterSection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FilterSectionVariant {
    /// An outlined screen.
    #[default]
    Outline,
    /// An inverse screen.
    Inverse,
}

/// What a [`FilterSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterSectionEvent {
    /// Another filter type was chosen.
    #[args(kind)]
    Kind(u32),
    /// The cutoff and Q changed.
    #[args(hz, q)]
    Change(f32, f32),
    /// The envelope amount moved.
    #[args(amount)]
    Amount(f32),
    /// Key tracking was switched.
    #[args(on)]
    Track(bool),
}

/// the synth's filter: the type and response curve with cutoff and resonance, the envelope amount, and key tracking on or off.
#[component]
pub fn FilterSection(props: FilterSectionProps, cx: Scope<FilterSectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    filter_curve().label(copy::FS_CURVE()).types(props.types).value(props.kind).values(props.values).labels(split(copy::FS_WORDS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { FilterSectionVariant::Outline => FilterCurveVariant::Outline, FilterSectionVariant::Inverse => FilterCurveVariant::Inverse }))
                        .on_type(move |i: &u32| cx.emit(FilterSectionEvent::Kind(*i)))
                        .on_change(move |e: &FilterCurveEvent| if let FilterCurveEvent::Change(f, q) = e { cx.emit(FilterSectionEvent::Change(*f, *q)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().label(copy::FS_AMOUNT()).value(props.amount).min(-1.0).max(1.0).step(0.01).size(Size::Small).on_change(move |v: &f32| cx.emit(FilterSectionEvent::Amount(*v)))
                        )
                        .child(
                            switch().label(copy::FS_TRACK()).on(copy::FS_ON()).off(copy::FS_OFF()).checked(props.checked).size(Size::Small).on_change(move |v: &bool| cx.emit(FilterSectionEvent::Track(*v)))
                        )
                )
        })
    })
}
