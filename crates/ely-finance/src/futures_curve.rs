//! 0374 FuturesCurve: settlement prices across contract months as a term structure, contango or backwardation named on a badge. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, LineChartVariant, PanelVariant, Size, badge, line_chart, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FuturesCurve`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FuturesCurveProps {
    /// Contract months, nearest first.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Settlement per month.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The prior session's curve.
    #[prop(default)]
    pub prior: Prop<Vec<f64>>,
    /// The product, as the caller writes it.
    #[prop(default)]
    pub contract: Prop<SharedString>,
    /// Line or area.
    #[prop(default)]
    pub variant: Prop<FuturesCurveVariant>,
}

/// The looks of [`FuturesCurve`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FuturesCurveVariant {
    /// Lines.
    #[default]
    Line,
    /// The curve filled.
    Area,
}

/// settlement prices across contract months as a term structure, contango or backwardation named on a badge.
#[component]
pub fn FuturesCurve(props: FuturesCurveProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let series: Vec<SharedString> = [copy::FC_TODAY(), copy::FC_PRIOR()].map(SharedString::from).to_vec();
            let shape = move || props.prices.with(|p| if p.last() >= p.first() { copy::FC_CONTANGO() } else { copy::FC_BACKWARDATION() });
            panel().title(props.contract).meta(copy::FC_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    badge().label(Prop::bind(move || SharedString::from(shape()))).variant(BadgeVariant::Outline).size(Size::Small)
                )
                .child(
                    line_chart().label(copy::FC_TITLE()).series(series).ticks(props.months).unit(copy::FC_UNIT())
                        .values(Prop::bind(move || vec![props.prices.get(), props.prior.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { FuturesCurveVariant::Line => LineChartVariant::Line, FuturesCurveVariant::Area => LineChartVariant::Area }))
                )
        })
    })
}
