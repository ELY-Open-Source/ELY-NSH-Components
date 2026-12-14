//! 0412 RealizedGainsReport: the year's realised gains split short and long term on a stacked bar per month, the totals and the CSV export. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, ButtonVariant, PanelVariant, Size, StackVariant, bar_chart, button, kpi_strip, panel, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RealizedGainsReport`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RealizedGainsReportProps {
    /// Tax years.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// Per month: short-term and long-term gain.
    #[prop(default)]
    pub months: Prop<Vec<Vec<f64>>>,
    /// Short, long and total, as the caller writes them.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// The year shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<RealizedGainsReportVariant>,
}

/// The looks of [`RealizedGainsReport`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RealizedGainsReportVariant {
    /// Bars stacked.
    #[default]
    Stacked,
    /// Bars side by side.
    Grouped,
}

/// What a [`RealizedGainsReport`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RealizedGainsReportEvent {
    /// Another year was shown.
    #[args(index)]
    Year(u32),
    /// Export was asked for.
    Export,
}

/// the year's realised gains split short and long term on a stacked bar per month, the totals and the CSV export.
#[component]
pub fn RealizedGainsReport(props: RealizedGainsReportProps, cx: Scope<RealizedGainsReportEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let year = signal(0u32);
            effect(move || year.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::RG_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::RG_YEAR()).items(props.years).value(Prop::bind(move || year.get())).size(Size::Small)
                                .on_change(move |i: &u32| { year.set(*i); cx.emit(RealizedGainsReportEvent::Year(*i)); })
                        )
                        .child(
                            button().label(copy::RG_EXPORT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(RealizedGainsReportEvent::Export))
                        )
                )
                .child(
                    bar_chart().label(copy::RG_TITLE()).series(split(copy::RG_SERIES())).categories(split(copy::RG_MONTHS())).values(props.months).unit(copy::RG_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { RealizedGainsReportVariant::Stacked => BarChartVariant::Stacked, RealizedGainsReportVariant::Grouped => BarChartVariant::Grouped }))
                )
                .child(
                    kpi_strip().label(copy::RG_TOTALS()).items(split(copy::RG_TOTAL_NAMES())).values(props.totals)
                )
        })
    })
}
