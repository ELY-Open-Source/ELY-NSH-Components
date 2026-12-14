//! 1348 TunerDisplay: a tuner: the note heard as a big figure, a needle from flat to sharp in cents, a lamp lit when in tune, and the instrument's tuning. (compose 39f40aa2)

use ely_nsh_base::{AnalogGaugeVariant, LedIndicatorVariant, Size, StackVariant, analog_gauge, dropdown_menu, led_indicator, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TunerDisplay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TunerDisplayProps {
    /// The note heard.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// How far off, -50 flat to 50 sharp.
    #[prop(default)]
    pub cents: Prop<f32>,
    /// The tunings to choose.
    #[prop(default)]
    pub tunings: Prop<Vec<SharedString>>,
    /// The tuning in use.
    #[prop(default)]
    pub tuning: Prop<u32>,
    /// Panel or ink needle.
    #[prop(default)]
    pub variant: Prop<TunerDisplayVariant>,
}

/// The looks of [`TunerDisplay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TunerDisplayVariant {
    /// A panel face.
    #[default]
    Panel,
    /// An ink face.
    Ink,
}

/// What a [`TunerDisplay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TunerDisplayEvent {
    /// Another tuning was chosen.
    #[args(tuning)]
    Tuning(u32),
}

/// a tuner: the note heard as a big figure, a needle from flat to sharp in cents, a lamp lit when in tune, and the instrument's tuning.
#[component]
pub fn TunerDisplay(props: TunerDisplayProps, cx: Scope<TunerDisplayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let part = move |sharp: bool| props.note.with(|n| { let at = n.find('#').unwrap_or(n.len()); SharedString::from(if sharp { n[at..].to_string() } else { n[..at].to_string() }) });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::TU_NOTE()).value(Prop::bind(move || part(false))).unit(Prop::bind(move || part(true))).places(3).size(Size::Large)
                        )
                        .child(
                            led_indicator().label(copy::TU_IN_TUNE()).lit(Prop::bind(move || props.cents.get().abs() < 3.0)).on(copy::TU_ON()).off(copy::TU_OFF()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
                .child(
                    analog_gauge().label(copy::TU_NEEDLE()).value(props.cents).min(-50.0).max(50.0).labels(split(copy::TU_SCALE()))
                        .variant(Prop::bind(move || match props.variant.get() { TunerDisplayVariant::Panel => AnalogGaugeVariant::Panel, TunerDisplayVariant::Ink => AnalogGaugeVariant::Ink }))
                )
                .child(
                    dropdown_menu().label(copy::TU_TUNING()).trigger(copy::TU_PICK()).checked(copy::TU_CHECKED()).items(props.tunings).value(props.tuning).size(Size::Small).on_change(move |i: &u32| cx.emit(TunerDisplayEvent::Tuning(*i)))
                )
        })
    })
}
