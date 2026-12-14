//! 0432 CorrelationMatrix: pairwise correlations as a shaded matrix with its scale; a press on a cell names the pair. (compose b5d59089)

use ely_nsh_base::{HeatmapVariant, PanelVariant, heatmap, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CorrelationMatrix`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CorrelationMatrixProps {
    /// Asset names, rows and columns alike.
    #[prop(default)]
    pub assets: Prop<Vec<SharedString>>,
    /// Correlation per pair, -1 to 1.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<CorrelationMatrixVariant>,
}

/// The looks of [`CorrelationMatrix`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CorrelationMatrixVariant {
    /// Shaded cells.
    #[default]
    Cells,
    /// Sized dots.
    Dots,
}

/// What a [`CorrelationMatrix`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CorrelationMatrixEvent {
    /// A cell was picked, row-major.
    #[args(index)]
    Select(u32),
}

/// pairwise correlations as a shaded matrix with its scale; a press on a cell names the pair.
#[component]
pub fn CorrelationMatrix(props: CorrelationMatrixProps, cx: Scope<CorrelationMatrixEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::CM_TITLE()).variant(PanelVariant::Inset)
                .child(
                    heatmap().label(copy::CM_TITLE()).rows(props.assets).columns(props.assets).values(props.values).legend(ely_nsh_base::copy::parts(copy::CM_LEGEND()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { CorrelationMatrixVariant::Cells => HeatmapVariant::Cells, CorrelationMatrixVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(CorrelationMatrixEvent::Select(*i)))
                )
        })
    })
}
