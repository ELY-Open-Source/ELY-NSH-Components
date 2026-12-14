//! 2402 LeakDetection: leak detection: an alarm with a key to send a patrol, the estimated leak site, and the line's mass balance over the last hours. (compose df1b3680)

use ely_nsh_base::{AlertVariant, DescriptionListVariant, LineChartVariant, StackVariant, alert, description_list, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LeakDetection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LeakDetectionProps {
    /// The estimated distance, segment and confidence.
    #[prop(default)]
    pub site: Prop<Vec<SharedString>>,
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Inflow less outflow each hour, in percent.
    #[prop(default)]
    pub imbalance: Prop<Vec<f64>>,
    /// Danger or a warning.
    #[prop(default)]
    pub variant: Prop<LeakDetectionVariant>,
}

/// The looks of [`LeakDetection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LeakDetectionVariant {
    /// Danger.
    #[default]
    Danger,
    /// A warning.
    Warning,
}

/// What a [`LeakDetection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LeakDetectionEvent {
    /// Send a patrol was pressed.
    Patrol,
    /// The alarm was dismissed.
    Dismiss,
}

/// leak detection: an alarm with a key to send a patrol, the estimated leak site, and the line's mass balance over the last hours.
#[component]
pub fn LeakDetection(props: LeakDetectionProps, cx: Scope<LeakDetectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(copy::LD_TITLE()).body(copy::LD_BODY()).action(copy::LD_PATROL()).dismiss(copy::LD_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { LeakDetectionVariant::Danger => AlertVariant::Danger, LeakDetectionVariant::Warning => AlertVariant::Warning }))
                        .on_action(move || cx.emit(LeakDetectionEvent::Patrol)).on_dismiss(move || cx.emit(LeakDetectionEvent::Dismiss))
                )
                .child(
                    description_list().title(copy::LD_SITE()).terms(split(copy::LD_TERMS())).details(props.site).variant(DescriptionListVariant::Rows)
                )
                .child(
                    line_chart().label(copy::LD_BALANCE()).series(split(copy::LD_SERIES())).values(Prop::bind(move || vec![props.imbalance.get()])).ticks(props.hours).unit(copy::LD_PERCENT()).variant(LineChartVariant::Line)
                )
        })
    })
}
