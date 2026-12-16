//! 1065 DateRangeBar: the period a dashboard covers: preset ranges in a segmented strip, a custom range on a calendar, and a switch to compare with the period before. (compose ffc44666)

use ely_nsh_base::{DatePickerVariant, SegmentedControlVariant, Size, StackVariant, date_picker, segmented_control, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DateRangeBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DateRangeBarProps {
    /// The custom range to start with, start/end.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Outlined or solid presets.
    #[prop(default)]
    pub variant: Prop<DateRangeBarVariant>,
    /// The strip's height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`DateRangeBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DateRangeBarVariant {
    /// Outlined presets.
    #[default]
    Outline,
    /// Solid presets.
    Solid,
}

/// What a [`DateRangeBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DateRangeBarEvent {
    /// A preset range was chosen.
    #[args(preset)]
    Preset(u32),
    /// A custom range was chosen, start/end.
    #[args(range)]
    Range(String),
    /// Comparing with the period before was turned on or off.
    #[args(on)]
    Compare(bool),
}

/// the period a dashboard covers: preset ranges in a segmented strip, a custom range on a calendar, and a switch to compare with the period before.
#[component]
pub fn DateRangeBar(props: DateRangeBarProps, cx: Scope<DateRangeBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let preset = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    segmented_control().label(copy::DR_PERIOD()).items(split(copy::DR_PRESETS())).value(Prop::bind(move || preset.get())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { DateRangeBarVariant::Outline => SegmentedControlVariant::Outline, DateRangeBarVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| { preset.set(*i); cx.emit(DateRangeBarEvent::Preset(*i)) })
                )
                .child(
                    date_picker().label(copy::DR_RANGE()).value(props.value).keys(split(copy::DR_KEYS())).weekdays(split(copy::DR_WEEKDAYS())).months(split(copy::DR_MONTHS())).variant(DatePickerVariant::Range).size(props.size)
                        .on_change(move |v: &String| cx.emit(DateRangeBarEvent::Range(v.clone())))
                )
                .child(
                    switch().label(copy::DR_COMPARE()).on(copy::DR_ON()).off(copy::DR_OFF()).size(Size::Small).on_change(move |v: &bool| cx.emit(DateRangeBarEvent::Compare(*v)))
                )
        })
    })
}
