//! 0487 InterestEarnedCard: interest earned this year as a figure, each month's interest as a line, the rate and payment day listed. (compose 4b766c6f)

use ely_nsh_base::{DescriptionListVariant, LineChartVariant, PanelVariant, Size, description_list, line_chart, number_display, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InterestEarnedCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InterestEarnedCardProps {
    /// Interest earned this year.
    #[prop(default)]
    pub total: Prop<f64>,
    /// Interest per month.
    #[prop(default)]
    pub monthly: Prop<Vec<f64>>,
    /// The month names.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Rate, paid on and next payment, as the caller writes them.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<InterestEarnedCardVariant>,
}

/// The looks of [`InterestEarnedCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InterestEarnedCardVariant {
    /// A line.
    #[default]
    Line,
    /// A filled area.
    Area,
}

/// interest earned this year as a figure, each month's interest as a line, the rate and payment day listed.
#[component]
pub fn InterestEarnedCard(props: InterestEarnedCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::IE_TITLE()).variant(PanelVariant::Inset)
                .child(
                    number_display().value(props.total).decimals(2).label(copy::IE_YEAR()).unit(props.currency).size(Size::Large)
                )
                .child(
                    line_chart().label(copy::IE_CHART()).series(split(copy::IE_SERIES())).ticks(props.months).unit(props.currency)
                        .values(Prop::bind(move || vec![props.monthly.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { InterestEarnedCardVariant::Line => LineChartVariant::Line, InterestEarnedCardVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    description_list().title(copy::IE_TERMS()).terms(split(copy::IE_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
