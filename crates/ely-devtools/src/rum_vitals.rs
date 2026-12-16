//! 1215 RumVitals: what real users feel: largest paint, input delay and layout shift at the 75th percentile with their change and a good, fair or poor rating, and each page's paint times as a box plot. (compose 82517136)

use ely_nsh_base::{BoxPlotVariant, StackVariant, box_plot, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RumVitals`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RumVitalsProps {
    /// Largest paint in ms, input delay in ms, layout shift, at the 75th percentile.
    #[prop(default)]
    pub vitals: Prop<Vec<f64>>,
    /// The same three for the previous period.
    #[prop(default)]
    pub previous: Prop<Vec<f64>>,
    /// The pages.
    #[prop(default)]
    pub pages: Prop<Vec<SharedString>>,
    /// Each page's largest-paint samples in ms.
    #[prop(default)]
    pub samples: Prop<Vec<Vec<f64>>>,
    /// Boxes or points.
    #[prop(default)]
    pub variant: Prop<RumVitalsVariant>,
}

/// The looks of [`RumVitals`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RumVitalsVariant {
    /// Boxes.
    #[default]
    Box,
    /// Points.
    Points,
}

/// what real users feel: largest paint, input delay and layout shift at the 75th percentile with their change and a good, fair or poor rating, and each page's paint times as a box plot.
#[component]
pub fn RumVitals(props: RumVitalsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = |v: &Vec<f64>, k: usize| v.get(k).copied().unwrap_or(0.0);
            let rate = |k: usize, x: f64| { let (good, poor) = [(2500.0, 4000.0), (200.0, 500.0), (0.1, 0.25)][k]; if x <= good { 0 } else if x <= poor { 1 } else { 2 } };
            let tiles = dynamic(move || stack().variant(StackVariant::Row).children((0..3).map(move |k| { let now = props.vitals.with(|v| pick(v, k)); let was = props.previous.with(|v| pick(v, k));
                stat_card().label(SharedString::from(ely_nsh_base::copy::parts(copy::RV_NAMES()).into_iter().nth(k).unwrap_or_default()))
                    .value(SharedString::from(ely_nsh_base::copy::parts(copy::RV_VALUES()).into_iter().nth(k).unwrap_or_default().replace("{n}", &if k == 2 { format!("{now:.2}") } else { format!("{now:.0}") })))
                    .delta(SharedString::from(if k == 2 { format!("{:+.2}", now - was) } else { format!("{:+.0}", now - was) }))
                    .up(copy::RV_UP()).down(copy::RV_DOWN()).trend(Vec::<f32>::new())
                    .period(SharedString::from(ely_nsh_base::copy::parts(copy::RV_RATINGS()).into_iter().nth(rate(k, now)).unwrap_or_default())) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    tiles
                )
                .child(
                    box_plot().label(copy::RV_LABEL()).groups(props.pages).values(props.samples).unit(copy::RV_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { RumVitalsVariant::Box => BoxPlotVariant::Box, RumVitalsVariant::Points => BoxPlotVariant::Points }))
                )
        })
    })
}
