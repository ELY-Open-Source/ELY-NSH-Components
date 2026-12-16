//! 1229 QueryPlanView: how the database runs a query: a warning when it scans a whole table, the plan as an outline with rows and cost per step, and the cost of each step as tiles. (compose 82517136)

use ely_nsh_base::{CalloutVariant, StackVariant, TreeTableVariant, TreemapVariant, callout, stack, tree_table, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QueryPlanView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueryPlanViewProps {
    /// The plan's steps, in outline order.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// Each step's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Rows each step returns.
    #[prop(default)]
    pub rows: Prop<Vec<f64>>,
    /// Each step's cost.
    #[prop(default)]
    pub costs: Prop<Vec<f64>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<QueryPlanViewVariant>,
}

/// The looks of [`QueryPlanView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueryPlanViewVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`QueryPlanView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueryPlanViewEvent {
    /// A step was opened.
    #[args(step)]
    Step(u32),
}

/// how the database runs a query: a warning when it scans a whole table, the plan as an outline with rows and cost per step, and the cost of each step as tiles.
#[component]
pub fn QueryPlanView(props: QueryPlanViewProps, cx: Scope<QueryPlanViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let scan = move || props.steps.with(|s| s.iter().any(|x| x.to_lowercase().contains("seq scan")));
            let word = |s: SharedString, b: bool| ely_nsh_base::copy::part(s, b as usize);
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(Prop::bind(move || word(copy::QP_VERDICTS(), scan()))).body(Prop::bind(move || word(copy::QP_VERDICT_BODIES(), scan())))
                        .variant(Prop::bind(move || if scan() { CalloutVariant::Warning } else { CalloutVariant::Note }))
                )
                .child(
                    tree_table().label(copy::QP_LABEL()).columns(split(copy::QP_COLUMNS())).depths(props.depths)
                        .rows(Prop::bind(move || props.steps.with(|s| props.rows.with(|r| props.costs.with(|c| s.iter().enumerate().map(|(i, x)| vec![x.clone(), SharedString::from(format!("{:.0}", r.get(i).copied().unwrap_or(0.0))), SharedString::from(format!("{:.1}", c.get(i).copied().unwrap_or(0.0)))]).collect::<Vec<_>>())))))
                        .variant(Prop::bind(move || match props.variant.get() { QueryPlanViewVariant::Table => TreeTableVariant::Table, QueryPlanViewVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(QueryPlanViewEvent::Step(*i)))
                )
                .child(
                    treemap().label(copy::QP_COST()).items(props.steps).values(props.costs).unit(copy::QP_UNIT()).variant(TreemapVariant::Outline)
                )
        })
    })
}
