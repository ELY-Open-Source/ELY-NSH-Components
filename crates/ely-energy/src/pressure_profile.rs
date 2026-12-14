//! 2400 PressureProfile: pressure along the line: operating pressure against the maximum allowed by distance, and a lamp once it runs over anywhere. (compose df1b3680)

use ely_nsh_base::{LedIndicatorVariant, LineChartVariant, StackVariant, led_indicator, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PressureProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PressureProfileProps {
    /// The distances along the line.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Operating pressure at each.
    #[prop(default)]
    pub operating: Prop<Vec<f64>>,
    /// The maximum allowed at each.
    #[prop(default)]
    pub allowed: Prop<Vec<f64>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<PressureProfileVariant>,
}

/// The looks of [`PressureProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PressureProfileVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// pressure along the line: operating pressure against the maximum allowed by distance, and a lamp once it runs over anywhere.
#[component]
pub fn PressureProfile(props: PressureProfileProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    led_indicator().label(copy::PF_OVER()).lit(Prop::bind(move || props.operating.with(|o| o.iter().zip(props.allowed.get()).any(|(a, m)| *a > m)))).on(copy::PF_YES()).off(copy::PF_NO()).variant(LedIndicatorVariant::Accent)
                )
                .child(
                    line_chart().label(copy::PF_TITLE()).series(split(copy::PF_SERIES())).values(Prop::bind(move || vec![props.operating.get(), props.allowed.get()])).ticks(props.posts).unit(copy::PF_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { PressureProfileVariant::Line => LineChartVariant::Line, PressureProfileVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
