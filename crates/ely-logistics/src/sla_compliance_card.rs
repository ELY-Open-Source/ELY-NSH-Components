//! 0806 SlaComplianceCard: how a customer's service levels are being met: overall compliance on a ring, a lamp lit while any is breached, each SLA's target and actual, and the recent trend. (compose ad5a89da)

use ely_nsh_base::{CardVariant, DescriptionListVariant, LedIndicatorVariant, ProgressRingVariant, SparklineVariant, StackVariant, card, description_list, led_indicator, progress_ring, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SlaComplianceCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SlaComplianceCardProps {
    /// The customer.
    #[prop(default)]
    pub customer: Prop<SharedString>,
    /// Overall compliance, 0 to 100.
    #[prop(default)]
    pub compliance: Prop<f64>,
    /// The service levels.
    #[prop(default)]
    pub slas: Prop<Vec<SharedString>>,
    /// Each one's target and actual.
    #[prop(default)]
    pub results: Prop<Vec<SharedString>>,
    /// A level is breached.
    #[prop(default)]
    pub breached: Prop<bool>,
    /// Compliance over recent weeks.
    #[prop(default)]
    pub trend: Prop<Vec<f64>>,
    /// A tick or segment ring.
    #[prop(default)]
    pub variant: Prop<SlaComplianceCardVariant>,
}

/// The looks of [`SlaComplianceCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SlaComplianceCardVariant {
    /// A tick ring.
    #[default]
    Ticks,
    /// A segment ring.
    Segments,
}

/// how a customer's service levels are being met: overall compliance on a ring, a lamp lit while any is breached, each SLA's target and actual, and the recent trend.
#[component]
pub fn SlaComplianceCard(props: SlaComplianceCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.customer).meta(copy::SA_TITLE()).variant(CardVariant::Outline)
                .child(
                    stack().variant(StackVariant::Fold)
                        .child(
                            progress_ring().label(copy::SA_COMPLIANCE()).value(props.compliance).format(copy::SA_FORMAT())
                                .variant(Prop::bind(move || match props.variant.get() { SlaComplianceCardVariant::Ticks => ProgressRingVariant::Ticks, SlaComplianceCardVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            led_indicator().label(copy::SA_BREACH()).lit(props.breached).on(copy::SA_BREACHED()).off(copy::SA_MET()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    description_list().title(copy::SA_LEVELS()).terms(props.slas).details(props.results).variant(DescriptionListVariant::Rows)
                )
                .child(
                    sparkline().label(copy::SA_TREND()).values(props.trend).unit(copy::SA_PERCENT()).variant(SparklineVariant::Bars)
                )
        })
    })
}
