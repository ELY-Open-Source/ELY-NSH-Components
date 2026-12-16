//! 1103 PlanComparison: every feature of every plan: features grouped under their areas in an outline table, a cell per plan, with views that narrow it to one area. (compose ffc44666)

use ely_nsh_base::{Size, StackVariant, TreeTableVariant, segmented_nav, stack, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlanComparison`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlanComparisonProps {
    /// The plans, one column each.
    #[prop(default)]
    pub plans: Prop<Vec<SharedString>>,
    /// The feature areas.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// The features.
    #[prop(default)]
    pub features: Prop<Vec<SharedString>>,
    /// The area each feature belongs to.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The cells: one row per feature, one text per plan.
    #[prop(default)]
    pub values: Prop<Vec<Vec<SharedString>>>,
    /// A ruled or outlined table.
    #[prop(default)]
    pub variant: Prop<PlanComparisonVariant>,
}

/// The looks of [`PlanComparison`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlanComparisonVariant {
    /// A ruled table.
    #[default]
    Table,
    /// An outlined table.
    Outline,
}

/// What a [`PlanComparison`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlanComparisonEvent {
    /// A feature's row was chosen.
    #[args(feature)]
    Select(u32),
}

/// every feature of every plan: features grouped under their areas in an outline table, a cell per plan, with views that narrow it to one area.
#[component]
pub fn PlanComparison(props: PlanComparisonProps, cx: Scope<PlanComparisonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let area = signal(0u32);
            let shown = move |a: usize| area.get() == 0 || area.get() as usize == a + 1;
            let layout = move || { let mut rows = Vec::new(); let mut depths = Vec::new(); let mut map = Vec::new();
                props.areas.with(|areas| for (a, name) in areas.iter().enumerate() { if !shown(a) { continue } rows.push(vec![name.clone()]); depths.push(0u32); map.push(None);
                    props.features.with(|f| props.members.with(|m| for (i, feat) in f.iter().enumerate() { if m.get(i).copied() == Some(a as u32) { let mut row = vec![feat.clone()]; row.extend(props.values.with(|v| v.get(i).cloned().unwrap_or_default())); rows.push(row); depths.push(1); map.push(Some(i as u32)) } })) });
                (rows, depths, map) };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::PC_AREAS()).current(Prop::bind(move || area.get())).size(Size::Small).on_change(move |i: &u32| area.set(*i))
                        .items(Prop::bind(move || { let mut v = vec![SharedString::from(copy::PC_ALL())]; v.extend(props.areas.get()); v }))
                        .counts(Prop::bind(move || { let m = props.members.get(); let mut v = vec![SharedString::from(m.len().to_string())]; v.extend(props.areas.with(|a| (0..a.len()).map(|i| SharedString::from(m.iter().filter(|x| **x as usize == i).count().to_string())).collect::<Vec<_>>())); v }))
                )
                .child(
                    tree_table().label(copy::PC_LABEL()).columns(Prop::bind(move || { let mut c = vec![SharedString::from(copy::PC_FEATURE())]; c.extend(props.plans.get()); c }))
                        .rows(Prop::bind(move || layout().0)).depths(Prop::bind(move || layout().1))
                        .variant(Prop::bind(move || match props.variant.get() { PlanComparisonVariant::Table => TreeTableVariant::Table, PlanComparisonVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| { if let Some(Some(f)) = layout().2.get(*i as usize) { cx.emit(PlanComparisonEvent::Select(*f)) } })
                )
        })
    })
}
