//! 2406 TerminalLoading: the loading rack: each bay's trucks booked by hour on a chart, and a key to call the next truck. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, GanttChartVariant, StackVariant, button, gantt_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TerminalLoading`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TerminalLoadingProps {
    /// Each truck booked.
    #[prop(default)]
    pub trucks: Prop<Vec<SharedString>>,
    /// Each booking's first hour, from 1.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each booking's length in hours.
    #[prop(default)]
    pub hours: Prop<Vec<u32>>,
    /// The hour now.
    #[prop(default)]
    pub now: Prop<u32>,
    /// Bars or ruled.
    #[prop(default)]
    pub variant: Prop<TerminalLoadingVariant>,
}

/// The looks of [`TerminalLoading`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TerminalLoadingVariant {
    /// Bars.
    #[default]
    Bars,
    /// Ruled.
    Ruled,
}

/// What a [`TerminalLoading`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerminalLoadingEvent {
    /// A booking was opened.
    #[args(booking)]
    Open(u32),
    /// Call next was pressed.
    Call,
}

/// the loading rack: each bay's trucks booked by hour on a chart, and a key to call the next truck.
#[component]
pub fn TerminalLoading(props: TerminalLoadingProps, cx: Scope<TerminalLoadingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gantt_chart().label(copy::TL_TITLE()).tasks(props.trucks).starts(props.starts).durations(props.hours).today(props.now).marks(split(copy::TL_MARKS())).bar(copy::TL_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { TerminalLoadingVariant::Bars => GanttChartVariant::Bars, TerminalLoadingVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| cx.emit(TerminalLoadingEvent::Open(*i)))
                )
                .child(
                    button().label(copy::TL_CALL()).variant(ButtonVariant::Primary).on_press(move || cx.emit(TerminalLoadingEvent::Call))
                )
        })
    })
}
