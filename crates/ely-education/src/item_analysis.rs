//! 1042 ItemAnalysis: how each test question behaved: each question placed by difficulty and discrimination, a table with both figures and a flag for questions to review, and the question chosen. (compose 0ca0a536)

use ely_nsh_base::{DataTableVariant, ScatterChartVariant, Size, StackVariant, data_table, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ItemAnalysis`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ItemAnalysisProps {
    /// Each question: number, difficulty, discrimination, flag.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each question as a point: series, difficulty, discrimination, size.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Scatter or bubbles.
    #[prop(default)]
    pub variant: Prop<ItemAnalysisVariant>,
}

/// The looks of [`ItemAnalysis`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemAnalysisVariant {
    /// Points.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`ItemAnalysis`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemAnalysisEvent {
    /// A question was chosen.
    #[args(question)]
    Select(u32),
}

/// how each test question behaved: each question placed by difficulty and discrimination, a table with both figures and a flag for questions to review, and the question chosen.
#[component]
pub fn ItemAnalysis(props: ItemAnalysisProps, cx: Scope<ItemAnalysisEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    scatter_chart().label(copy::IA_CHART()).series(split(copy::IA_SERIES())).points(props.points).units(split(copy::IA_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { ItemAnalysisVariant::Scatter => ScatterChartVariant::Scatter, ItemAnalysisVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    data_table().label(copy::IA_LABEL()).columns(split(copy::IA_COLUMNS())).rows(props.rows).empty(copy::IA_EMPTY()).sort(copy::IA_SORT()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ItemAnalysisEvent::Select(*i)))
                )
        })
    })
}
