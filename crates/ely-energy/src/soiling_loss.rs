//! 2323 SoilingLoss: dirt on the panels: the energy lost to soiling this month, the soiling ratio since the last clean, and a key to book a clean. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, LineChartVariant, StackVariant, StatCardVariant, button, line_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SoilingLoss`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SoilingLossProps {
    /// Energy lost this month.
    #[prop(default)]
    pub lost: Prop<SharedString>,
    /// The change from last month.
    #[prop(default)]
    pub delta: Prop<SharedString>,
    /// The days since the last clean.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// The soiling ratio each day, in percent.
    #[prop(default)]
    pub ratio: Prop<Vec<f64>>,
    /// A plate or ink.
    #[prop(default)]
    pub variant: Prop<SoilingLossVariant>,
}

/// The looks of [`SoilingLoss`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SoilingLossVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// What a [`SoilingLoss`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SoilingLossEvent {
    /// Book a clean was pressed.
    Clean,
}

/// dirt on the panels: the energy lost to soiling this month, the soiling ratio since the last clean, and a key to book a clean.
#[component]
pub fn SoilingLoss(props: SoilingLossProps, cx: Scope<SoilingLossEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::SO_LOST()).value(props.lost).delta(props.delta).up(copy::SO_UP()).down(copy::SO_DOWN()).period(copy::SO_PERIOD())
                        .variant(Prop::bind(move || match props.variant.get() { SoilingLossVariant::Plate => StatCardVariant::Plate, SoilingLossVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    line_chart().label(copy::SO_TITLE()).series(split(copy::SO_SERIES())).values(Prop::bind(move || vec![props.ratio.get()])).ticks(props.days).unit(copy::SO_PERCENT()).variant(LineChartVariant::Line)
                )
                .child(
                    button().label(copy::SO_CLEAN()).variant(ButtonVariant::Primary).on_press(move || cx.emit(SoilingLossEvent::Clean))
                )
        })
    })
}
