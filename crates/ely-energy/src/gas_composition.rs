//! 2407 GasComposition: gas quality: the heating value, Wobbe index and density, and the share of each component in a donut. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, PieChartVariant, StackVariant, description_list, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GasComposition`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GasCompositionProps {
    /// Heating value, Wobbe index and relative density.
    #[prop(default)]
    pub quality: Prop<Vec<SharedString>>,
    /// The components.
    #[prop(default)]
    pub components: Prop<Vec<SharedString>>,
    /// Each component's share, in mol %.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// A donut or a pie.
    #[prop(default)]
    pub variant: Prop<GasCompositionVariant>,
}

/// The looks of [`GasComposition`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GasCompositionVariant {
    /// A donut.
    #[default]
    Donut,
    /// A pie.
    Pie,
}

/// gas quality: the heating value, Wobbe index and density, and the share of each component in a donut.
#[component]
pub fn GasComposition(props: GasCompositionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    pie_chart().label(copy::GC_TITLE()).slices(props.components).values(props.shares).unit(copy::GC_MOL()).total(copy::GC_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { GasCompositionVariant::Donut => PieChartVariant::Donut, GasCompositionVariant::Pie => PieChartVariant::Pie }))
                )
                .child(
                    description_list().title(copy::GC_QUALITY()).terms(split(copy::GC_TERMS())).details(props.quality).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
