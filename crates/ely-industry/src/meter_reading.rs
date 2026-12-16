//! 2221 MeterReading: a meter to read on a round: the last reading on segments, the new reading to enter, how much it moved, and a key to save it. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, NumberFieldVariant, NumberRange, SegmentDisplayVariant, StackVariant, button, caption, heading, number_field, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MeterReading`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MeterReadingProps {
    /// The meter.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// The last reading.
    #[prop(default)]
    pub previous: Prop<f64>,
    /// The unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// LED or LCD digits.
    #[prop(default)]
    pub variant: Prop<MeterReadingVariant>,
}

/// The looks of [`MeterReading`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MeterReadingVariant {
    /// LED digits.
    #[default]
    Led,
    /// LCD digits.
    Lcd,
}

/// What a [`MeterReading`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MeterReadingEvent {
    /// The reading was saved.
    #[args(reading)]
    Save(f64),
}

/// a meter to read on a round: the last reading on segments, the new reading to enter, how much it moved, and a key to save it.
#[component]
pub fn MeterReading(props: MeterReadingProps, cx: Scope<MeterReadingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let read = signal(props.previous.get_untracked());
            effect(move || read.set(props.previous.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.tag).variant(HeadingVariant::Section)
                )
                .child(
                    segment_display().label(copy::MR_LAST()).value(Prop::bind(move || SharedString::from(format!("{:.1}", props.previous.get())))).unit(props.unit).places(8u32)
                        .variant(Prop::bind(move || match props.variant.get() { MeterReadingVariant::Led => SegmentDisplayVariant::Led, MeterReadingVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    number_field().label(copy::MR_NEW()).value(Prop::bind(move || read.get())).range(NumberRange::new(0.0, 99_999_999.0, 0.1)).units(Prop::bind(move || vec![props.unit.get()])).variant(NumberFieldVariant::Unit)
                        .on_change(move |v: &f64| read.set(*v))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::MR_MOVED().replace("{n}", &format!("{:.1}", read.get() - props.previous.get())).replace("{unit}", &props.unit.get()))))
                )
                .child(
                    button().label(copy::MR_SAVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || read.get() < props.previous.get())).on_press(move || cx.emit(MeterReadingEvent::Save(read.get_untracked())))
                )
        })
    })
}
