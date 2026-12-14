//! 2114 StackCount: a stack of one item: how many on counter cells out of the most a stack holds, and a stepper to split some off. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CounterVariant, NumberFieldVariant, NumberRange, Size, StackVariant, button, caption, counter, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StackCount`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StackCountProps {
    /// How many are stacked.
    #[prop(default)]
    pub count: Prop<u32>,
    /// The most a stack holds.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Cells or ink digits.
    #[prop(default)]
    pub variant: Prop<StackCountVariant>,
}

/// The looks of [`StackCount`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StackCountVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink digits.
    Ink,
}

/// What a [`StackCount`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StackCountEvent {
    /// Some were split off.
    #[args(count)]
    Split(u32),
}

/// a stack of one item: how many on counter cells out of the most a stack holds, and a stepper to split some off.
#[component]
pub fn StackCount(props: StackCountProps, cx: Scope<StackCountEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let take = signal(1.0f64);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(copy::SC_LABEL()).value(props.count).places(3u32)
                                .variant(Prop::bind(move || match props.variant.get() { StackCountVariant::Cells => CounterVariant::Cells, StackCountVariant::Ink => CounterVariant::Ink }))
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::SC_OF().replace("{max}", &props.max.get().to_string())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::SC_SPLIT_COUNT()).value(Prop::bind(move || take.get())).variant(NumberFieldVariant::Stepper).size(Size::Small)
                                .range(Prop::bind(move || NumberRange::new(1.0, (props.count.get().max(2) - 1) as f64, 1.0))).on_change(move |v: &f64| { take.set(*v) })
                        )
                        .child(
                            button().label(copy::SC_SPLIT()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || props.count.get() < 2))
                                .on_press(move || cx.emit(StackCountEvent::Split(take.get_untracked() as u32)))
                        )
                )
        })
    })
}
