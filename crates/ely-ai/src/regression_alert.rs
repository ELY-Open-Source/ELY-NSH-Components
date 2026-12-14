//! 2593 RegressionAlert: a score that fell: the suite and the drop, the score across runs against the baseline, and keys to open the run or mute the alert. (compose 56501100)

use ely_nsh_base::{AlertVariant, ButtonVariant, LineChartVariant, Size, StackVariant, alert, button, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RegressionAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RegressionAlertProps {
    /// The suite.
    #[prop(default)]
    pub suite: Prop<SharedString>,
    /// How far it fell.
    #[prop(default)]
    pub drop: Prop<SharedString>,
    /// The runs.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The score on each run.
    #[prop(default)]
    pub scores: Prop<Vec<f64>>,
    /// The baseline score.
    #[prop(default)]
    pub baseline: Prop<f64>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<RegressionAlertVariant>,
}

/// The looks of [`RegressionAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RegressionAlertVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// What a [`RegressionAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RegressionAlertEvent {
    /// Open run was pressed.
    Open,
    /// Mute was pressed.
    Mute,
}

/// a score that fell: the suite and the drop, the score across runs against the baseline, and keys to open the run or mute the alert.
#[component]
pub fn RegressionAlert(props: RegressionAlertProps, cx: Scope<RegressionAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().body(props.drop).variant(AlertVariant::Danger).title(Prop::bind(move || SharedString::from(copy::RA_TITLE().replace("{suite}", &props.suite.get()))))
                )
                .child(
                    line_chart().label(copy::RA_CHART()).series(split(copy::RA_SERIES())).ticks(props.ticks).unit(copy::RA_UNIT())
                        .values(Prop::bind(move || { let b = props.baseline.get(); vec![props.scores.get(), props.scores.with(|s| s.iter().map(|_| b).collect::<Vec<_>>())] }))
                        .variant(Prop::bind(move || match props.variant.get() { RegressionAlertVariant::Line => LineChartVariant::Line, RegressionAlertVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::RA_OPEN()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(RegressionAlertEvent::Open))
                        )
                        .child(
                            button().label(copy::RA_MUTE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(RegressionAlertEvent::Mute))
                        )
                )
        })
    })
}
