//! 0408 AssetClassBreakdown: the portfolio by asset class as stacked bars against the target mix, each class's drift listed. (compose a4d3ae6f)

use ely_base::{BarChartVariant, DescriptionListVariant, PanelVariant, bar_chart, description_list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssetClassBreakdown`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AssetClassBreakdownProps {
    /// Asset class names.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// Weight per class, percent.
    #[prop(default)]
    pub actual: Prop<Vec<f64>>,
    /// Target weight per class, percent.
    #[prop(default)]
    pub target: Prop<Vec<f64>>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<AssetClassBreakdownVariant>,
}

/// The looks of [`AssetClassBreakdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssetClassBreakdownVariant {
    /// Bars side by side.
    #[default]
    Grouped,
    /// Bars stacked.
    Stacked,
}

/// the portfolio by asset class as stacked bars against the target mix, each class's drift listed.
#[component]
pub fn AssetClassBreakdown(props: AssetClassBreakdownProps) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    let drift = move || props.actual.with(|a| a.iter().zip(props.target.get()).map(|(x, t)| SharedString::from(format!("{:+.1}", x - t))).collect::<Vec<_>>());
    panel().title(copy::AB_TITLE).variant(PanelVariant::Ruled)
        .child(
            bar_chart().label(copy::AB_TITLE).series(split(copy::AB_SERIES)).categories(props.classes).unit(copy::AB_UNIT)
                .values(Prop::bind(move || props.classes.with(|c| (0..c.len()).map(|i| vec![props.actual.with(|a| a.get(i).copied().unwrap_or_default()), props.target.with(|t| t.get(i).copied().unwrap_or_default())]).collect::<Vec<_>>())))
                .variant(Prop::bind(move || match props.variant.get() { AssetClassBreakdownVariant::Grouped => BarChartVariant::Grouped, AssetClassBreakdownVariant::Stacked => BarChartVariant::Stacked }))
        )
        .child(
            description_list().title(copy::AB_DRIFT).terms(props.classes).details(Prop::bind(drift)).variant(DescriptionListVariant::Cells)
        )
}
