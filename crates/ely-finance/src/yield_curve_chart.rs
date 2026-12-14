//! 0434 YieldCurveChart: treasury yields across maturities today, a month and a year ago, the 2s10s and 3m10y spreads on a strip, inversion flagged. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, LineChartVariant, PanelVariant, StackVariant, badge, kpi_strip, line_chart, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`YieldCurveChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct YieldCurveChartProps {
    /// Maturity labels, short to long.
    #[prop(default)]
    pub maturities: Prop<Vec<SharedString>>,
    /// Today, one month ago and one year ago.
    #[prop(default)]
    pub curves: Prop<Vec<Vec<f64>>>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<YieldCurveChartVariant>,
}

/// The looks of [`YieldCurveChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum YieldCurveChartVariant {
    /// Lines.
    #[default]
    Line,
    /// Today filled.
    Area,
}

/// treasury yields across maturities today, a month and a year ago, the 2s10s and 3m10y spreads on a strip, inversion flagged.
#[component]
pub fn YieldCurveChart(props: YieldCurveChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let today = move |m: &str| props.maturities.with(|ms| ms.iter().position(|x| x.as_str() == m)).and_then(|i| props.curves.with(|c| c.first().and_then(|t| t.get(i).copied()))).unwrap_or_default();
            let spread = move |a: SharedString, b: SharedString| (today(&b) - today(&a)) * 100.0;
            let inverted = move || spread(copy::YC_2Y(), copy::YC_10Y()) < 0.0;
            panel().title(copy::YC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            kpi_strip().label(copy::YC_SPREADS()).items(split(copy::YC_SPREAD_NAMES()))
                                .values(Prop::bind(move || vec![format!("{:+.0}", spread(copy::YC_2Y(), copy::YC_10Y())).into(), format!("{:+.0}", spread(copy::YC_3M(), copy::YC_10Y())).into()]))
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(if inverted() { copy::YC_INVERTED() } else { copy::YC_NORMAL() }))).variant(Prop::bind(move || if inverted() { BadgeVariant::Live } else { BadgeVariant::Outline }))
                        )
                )
                .child(
                    line_chart().label(copy::YC_TITLE()).series(split(copy::YC_SERIES())).values(props.curves).ticks(props.maturities).unit(copy::YC_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { YieldCurveChartVariant::Line => LineChartVariant::Line, YieldCurveChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
