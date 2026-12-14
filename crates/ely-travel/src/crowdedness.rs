//! 1759 Crowdedness: how full each carriage is as bars along the train, with the quietest carriage named under them. (compose f117ead0)

use ely_nsh_base::{BadgeVariant, BarChartVariant, StackVariant, TextVariant, badge, bar_chart, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Crowdedness`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrowdednessProps {
    /// The carriages, front first.
    #[prop(default)]
    pub carriages: Prop<Vec<SharedString>>,
    /// How full each is, 0 to 100.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// Bars or a histogram.
    #[prop(default)]
    pub variant: Prop<CrowdednessVariant>,
}

/// The looks of [`Crowdedness`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrowdednessVariant {
    /// Bars.
    #[default]
    Bars,
    /// A histogram.
    Histogram,
}

/// how full each carriage is as bars along the train, with the quietest carriage named under them.
#[component]
pub fn Crowdedness(props: CrowdednessProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let quietest = move || { let v = props.values.get(); let i = v.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i); props.carriages.with(|c| c.get(i).cloned().unwrap_or_default()) };
            stack().variant(StackVariant::Column)
                .child(
                    bar_chart().label(copy::CR_LABEL()).series(split(copy::CR_SERIES())).values(Prop::bind(move || vec![props.values.get()])).categories(props.carriages).unit(copy::CR_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { CrowdednessVariant::Bars => BarChartVariant::Grouped, CrowdednessVariant::Histogram => BarChartVariant::Histogram }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::CR_BEST()).variant(BadgeVariant::Accent)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::CR_QUIETEST().replace("{car}", &quietest())))).variant(TextVariant::Body)
                        )
                )
        })
    })
}
