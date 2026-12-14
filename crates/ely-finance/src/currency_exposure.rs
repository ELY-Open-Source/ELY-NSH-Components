//! 0414 CurrencyExposure: exposure by currency as bars net of hedges, the base currency's share on a ring and the hedge ratio per currency listed. (compose b5d59089)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, PanelVariant, Size, StackVariant, bar_chart, description_list, panel, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurrencyExposure`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurrencyExposureProps {
    /// Currency codes.
    #[prop(default)]
    pub currencies: Prop<Vec<SharedString>>,
    /// Gross exposure per currency, percent.
    #[prop(default)]
    pub gross: Prop<Vec<f64>>,
    /// Hedged share per currency, percent.
    #[prop(default)]
    pub hedged: Prop<Vec<f64>>,
    /// The base currency's share, 0 to 1.
    #[prop(default)]
    pub base: Prop<f64>,
    /// Grouped or stacked bars.
    #[prop(default)]
    pub variant: Prop<CurrencyExposureVariant>,
}

/// The looks of [`CurrencyExposure`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurrencyExposureVariant {
    /// Bars side by side.
    #[default]
    Grouped,
    /// Bars stacked.
    Stacked,
}

/// exposure by currency as bars net of hedges, the base currency's share on a ring and the hedge ratio per currency listed.
#[component]
pub fn CurrencyExposure(props: CurrencyExposureProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pairs = move || props.currencies.with(|c| (0..c.len()).map(|i| { let g = props.gross.with(|v| v.get(i).copied().unwrap_or_default()); let h = props.hedged.with(|v| v.get(i).copied().unwrap_or_default()); vec![g * (1.0 - h / 100.0), g * h / 100.0] }).collect::<Vec<_>>());
            panel().title(copy::CE_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::CE_BASE()).value(props.base).format(copy::CE_FORMAT()).size(Size::Small)
                        )
                        .child(
                            bar_chart().label(copy::CE_TITLE()).series(split(copy::CE_SERIES())).categories(props.currencies).values(Prop::bind(pairs)).unit(copy::CE_UNIT())
                                .variant(Prop::bind(move || match props.variant.get() { CurrencyExposureVariant::Grouped => BarChartVariant::Grouped, CurrencyExposureVariant::Stacked => BarChartVariant::Stacked }))
                        )
                )
                .child(
                    description_list().title(copy::CE_HEDGES()).terms(props.currencies).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || props.hedged.with(|h| h.iter().map(|v| SharedString::from(format!("{v:.0}%"))).collect::<Vec<_>>())))
                )
        })
    })
}
