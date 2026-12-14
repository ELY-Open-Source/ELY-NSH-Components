//! 2590 ScoreMatrix: scores of models across evals: a heading, then a model by eval table shaded by score with totals. (compose 56501100)

use ely_nsh_base::{PanelVariant, PivotTableVariant, panel, pivot_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScoreMatrix`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScoreMatrixProps {
    /// The models, down the side.
    #[prop(default)]
    pub models: Prop<Vec<SharedString>>,
    /// The evals, across the top.
    #[prop(default)]
    pub evals: Prop<Vec<SharedString>>,
    /// Each model's score on each eval.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Heat or plain.
    #[prop(default)]
    pub variant: Prop<ScoreMatrixVariant>,
}

/// The looks of [`ScoreMatrix`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScoreMatrixVariant {
    /// Heat.
    #[default]
    Heat,
    /// Plain.
    Plain,
}

/// What a [`ScoreMatrix`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScoreMatrixEvent {
    /// A model was opened.
    #[args(model)]
    Open(u32),
}

/// scores of models across evals: a heading, then a model by eval table shaded by score with totals.
#[component]
pub fn ScoreMatrix(props: ScoreMatrixProps, cx: Scope<ScoreMatrixEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::SX_TITLE()).variant(PanelVariant::Inset)
                .child(
                    pivot_table().label(copy::SX_TITLE()).row_field(copy::SX_MODEL()).column_field(copy::SX_EVAL()).rows(props.models).columns(props.evals).values(props.values).total(copy::SX_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { ScoreMatrixVariant::Heat => PivotTableVariant::Heat, ScoreMatrixVariant::Plain => PivotTableVariant::Plain }))
                        .on_select(move |i: &u32| cx.emit(ScoreMatrixEvent::Open(*i)))
                )
        })
    })
}
