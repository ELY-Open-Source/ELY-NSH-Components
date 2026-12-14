//! 0672 SpinWheel: a prize wheel drawn as slices of the prizes, spun with a key while spins remain, the prize it lands on shown after. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CalloutVariant, PieChartVariant, Size, StackVariant, TextVariant, button, callout, pie_chart, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpinWheel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpinWheelProps {
    /// The prizes round the wheel.
    #[prop(default)]
    pub prizes: Prop<Vec<SharedString>>,
    /// The prize the next spin lands on.
    #[prop(default)]
    pub result: Prop<u32>,
    /// Spins left.
    #[prop(default)]
    pub spins: Prop<u32>,
    /// A pie or donut wheel.
    #[prop(default)]
    pub variant: Prop<SpinWheelVariant>,
}

/// The looks of [`SpinWheel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpinWheelVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut.
    Donut,
}

/// What a [`SpinWheel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SpinWheelEvent {
    /// The wheel was spun.
    Spin,
}

/// a prize wheel drawn as slices of the prizes, spun with a key while spins remain, the prize it lands on shown after.
#[component]
pub fn SpinWheel(props: SpinWheelProps, cx: Scope<SpinWheelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let left = signal(0u32);
            effect(move || left.set(props.spins.get()));
            let won = signal(None::<u32>);
            let prize = dynamic(move || match won.get() {
                Some(i) => callout().title(copy::SW_WON()).body(props.prizes.with(|p| p.get(i as usize).cloned().unwrap_or_default())).variant(CalloutVariant::Note).into_element(),
                None => text().text(copy::SW_HINT()).variant(TextVariant::Muted).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    pie_chart().label(copy::SW_WHEEL()).slices(props.prizes).total(copy::SW_CENTER())
                        .values(Prop::bind(move || vec![1.0; props.prizes.with(|p| p.len())]))
                        .variant(Prop::bind(move || match props.variant.get() { SpinWheelVariant::Pie => PieChartVariant::Pie, SpinWheelVariant::Donut => PieChartVariant::Donut }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::SW_SPIN()).variant(ButtonVariant::Accent).size(Size::Large).disabled(Prop::bind(move || left.get() == 0))
                                .on_press(move || { left.set(left.get().saturating_sub(1)); won.set(Some(props.result.get())); cx.emit(SpinWheelEvent::Spin) })
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::SW_LEFT().replace("{n}", &left.get().to_string()))))
                        )
                )
                .child(
                    prize
                )
        })
    })
}
