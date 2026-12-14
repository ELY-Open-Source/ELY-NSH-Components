//! 2354 IsolationStatus: insulation resistance: the reading on a dial, a lamp once it falls below the limit, and the past tests with their results. (compose df1b3680)

use ely_nsh_base::{AnalogGaugeVariant, LedIndicatorVariant, StackVariant, TimelineVariant, analog_gauge, led_indicator, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IsolationStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IsolationStatusProps {
    /// The insulation resistance, in MΩ.
    #[prop(default)]
    pub resistance: Prop<f32>,
    /// The lowest allowed resistance.
    #[prop(default)]
    pub limit: Prop<f32>,
    /// Each past test.
    #[prop(default)]
    pub tests: Prop<Vec<SharedString>>,
    /// When each ran.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each test's result.
    #[prop(default)]
    pub results: Prop<Vec<SharedString>>,
    /// A panel or ink.
    #[prop(default)]
    pub variant: Prop<IsolationStatusVariant>,
}

/// The looks of [`IsolationStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IsolationStatusVariant {
    /// A panel.
    #[default]
    Panel,
    /// Ink.
    Ink,
}

/// insulation resistance: the reading on a dial, a lamp once it falls below the limit, and the past tests with their results.
#[component]
pub fn IsolationStatus(props: IsolationStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            analog_gauge().label(copy::IS_TITLE()).value(props.resistance).min(0.0).max(Prop::bind(move || props.limit.get() * 10.0)).labels(split(copy::IS_LABELS()))
                                .variant(Prop::bind(move || match props.variant.get() { IsolationStatusVariant::Panel => AnalogGaugeVariant::Panel, IsolationStatusVariant::Ink => AnalogGaugeVariant::Ink }))
                        )
                        .child(
                            led_indicator().label(copy::IS_FAULT()).lit(Prop::bind(move || props.resistance.get() < props.limit.get())).on(copy::IS_LOW()).off(copy::IS_OK()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    timeline().label(copy::IS_HISTORY()).events(props.tests).times(props.times).details(props.results).now(copy::IS_LATEST()).current(Prop::bind(move || props.tests.with(|t| t.len().saturating_sub(1)) as u32)).variant(TimelineVariant::Ledger)
                )
        })
    })
}
