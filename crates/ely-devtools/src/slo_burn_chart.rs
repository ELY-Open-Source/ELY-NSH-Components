//! 1211 SloBurnChart: how fast an objective spends its error budget: the budget left on a meter, the burn rate against the target, a warning while it burns too fast, and the budget left day by day. (compose 849b3d11)

use ely_nsh_base::{AlertVariant, GaugeChartVariant, LineChartVariant, Size, StackVariant, alert, gauge_chart, line_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SloBurnChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SloBurnChartProps {
    /// The day names.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Error budget left each day, in percent.
    #[prop(default)]
    pub remaining: Prop<Vec<f64>>,
    /// The objective, in percent.
    #[prop(default)]
    pub target: Prop<f64>,
    /// The burn rate now; 1 spends the budget exactly over the window.
    #[prop(default)]
    pub burn: Prop<f64>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<SloBurnChartVariant>,
}

/// The looks of [`SloBurnChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SloBurnChartVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// how fast an objective spends its error budget: the budget left on a meter, the burn rate against the target, a warning while it burns too fast, and the budget left day by day.
#[component]
pub fn SloBurnChart(props: SloBurnChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let left = move || props.remaining.with(|r| r.last().copied().unwrap_or(0.0));
            let word = |s: SharedString, hot: bool| ely_nsh_base::copy::part(s, hot as usize);
            let hot = move || props.burn.get() > 1.0;
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            gauge_chart().label(copy::SB_LEFT()).value(Prop::bind(left)).max(100.0).unit(copy::SB_UNIT()).marks(split(copy::SB_MARKS())).variant(GaugeChartVariant::Meter).size(Size::Small)
                        )
                        .child(
                            stat_card().label(copy::SB_BURN()).delta("").up("").down("")
                                .value(Prop::bind(move || SharedString::from(copy::SB_RATE().replace("{n}", &format!("{:.1}", props.burn.get())))))
                                .period(Prop::bind(move || SharedString::from(copy::SB_TARGET().replace("{n}", &format!("{}", props.target.get())))))
                                .trend(Prop::bind(move || props.remaining.with(|r| r.iter().map(|x| *x as f32).collect::<Vec<_>>())))
                        )
                )
                .child(
                    alert().action("").dismiss("").title(Prop::bind(move || word(copy::SB_VERDICTS(), hot()))).body(Prop::bind(move || word(copy::SB_VERDICT_BODIES(), hot())))
                        .variant(Prop::bind(move || if hot() { AlertVariant::Warning } else { AlertVariant::Success }))
                )
                .child(
                    line_chart().label(copy::SB_LABEL()).series(vec![SharedString::from(copy::SB_SERIES())]).values(Prop::bind(move || vec![props.remaining.get()])).ticks(props.days).unit(copy::SB_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { SloBurnChartVariant::Line => LineChartVariant::Line, SloBurnChartVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
