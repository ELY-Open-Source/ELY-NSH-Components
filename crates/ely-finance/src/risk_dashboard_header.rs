//! 0437 RiskDashboardHeader: the book's risk at a glance: VaR, gross, net, leverage and margin used in a strip, the level on a badge and the limits lamp. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, HeadingVariant, KpiStripVariant, LedIndicatorVariant, StackVariant, badge, heading, kpi_strip, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RiskDashboardHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RiskDashboardHeaderProps {
    /// VaR, gross, net, leverage and margin used, as the caller writes them.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Risk level: low, elevated, high.
    #[prop(default)]
    pub level: Prop<u32>,
    /// A limit is breached.
    #[prop(default)]
    pub breached: Prop<bool>,
    /// Strip or ink.
    #[prop(default)]
    pub variant: Prop<RiskDashboardHeaderVariant>,
}

/// The looks of [`RiskDashboardHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RiskDashboardHeaderVariant {
    /// A ruled strip.
    #[default]
    Strip,
    /// An inverted strip.
    Ink,
}

/// the book's risk at a glance: VaR, gross, net, leverage and margin used in a strip, the level on a badge and the limits lamp.
#[component]
pub fn RiskDashboardHeader(props: RiskDashboardHeaderProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let level = move || ely_nsh_base::copy::parts(copy::RD_LEVELS()).into_iter().nth(props.level.get() as usize).unwrap_or_default().to_owned();
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::RD_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(level()))).variant(Prop::bind(move || if props.level.get() >= 2 { BadgeVariant::Live } else { BadgeVariant::Outline }))
                        )
                        .child(
                            led_indicator().label(copy::RD_LIMITS()).lit(props.breached).on(copy::RD_BREACHED()).off(copy::RD_WITHIN()).variant(LedIndicatorVariant::Signal)
                        )
                )
                .child(
                    kpi_strip().label(copy::RD_FIGURES()).items(split(copy::RD_FIGURE_NAMES())).values(props.figures)
                        .variant(Prop::bind(move || match props.variant.get() { RiskDashboardHeaderVariant::Strip => KpiStripVariant::Strip, RiskDashboardHeaderVariant::Ink => KpiStripVariant::Ink }))
                )
        })
    })
}
