//! 1028 StreakCounter: days in a row of study: the streak in counter cells, a lamp for each day this week, the best streak so far, the freezes left, and a key that spends one to save the streak. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CounterVariant, LedIndicatorVariant, Size, StackVariant, TextVariant, button, counter, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreakCounter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreakCounterProps {
    /// The current streak in days.
    #[prop(default)]
    pub days: Prop<u32>,
    /// The longest streak.
    #[prop(default)]
    pub best: Prop<u32>,
    /// The days this week with study, 0 for Monday.
    #[prop(default)]
    pub week: Prop<Vec<u32>>,
    /// Freezes left.
    #[prop(default)]
    pub freezes: Prop<u32>,
    /// Cells or ink counter.
    #[prop(default)]
    pub variant: Prop<StreakCounterVariant>,
}

/// The looks of [`StreakCounter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreakCounterVariant {
    /// Cells.
    #[default]
    Cells,
    /// Ink.
    Ink,
}

/// What a [`StreakCounter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StreakCounterEvent {
    /// A freeze was spent.
    Freeze,
}

/// days in a row of study: the streak in counter cells, a lamp for each day this week, the best streak so far, the freezes left, and a key that spends one to save the streak.
#[component]
pub fn StreakCounter(props: StreakCounterProps, cx: Scope<StreakCounterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::SC_DAYS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            let lamps = dynamic(move || {
                let lit = props.week.get();
                stack().variant(StackVariant::Row)
                    .children(names.clone().into_iter().enumerate().map(move |(i, d)| led_indicator().label(d).lit(lit.contains(&(i as u32))).on(copy::SC_STUDIED()).off(copy::SC_MISSED()).variant(LedIndicatorVariant::Accent).size(Size::Small)))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    counter().label(copy::SC_STREAK()).value(props.days).places(3).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { StreakCounterVariant::Cells => CounterVariant::Cells, StreakCounterVariant::Ink => CounterVariant::Ink }))
                )
                .child(
                    lamps
                )
                .child(
                    text().text(Prop::bind(move || SharedString::from(copy::SC_BEST().replace("{n}", &props.best.get().to_string())))).variant(TextVariant::Muted)
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::SC_FREEZE().replace("{n}", &props.freezes.get().to_string())))).variant(ButtonVariant::Outline).size(Size::Small)
                        .disabled(Prop::bind(move || props.freezes.get() == 0)).on_press(move || cx.emit(StreakCounterEvent::Freeze))
                )
        })
    })
}
