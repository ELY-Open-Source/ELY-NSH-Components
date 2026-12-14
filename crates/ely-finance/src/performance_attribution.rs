//! 0415 PerformanceAttribution: excess return taken apart: allocation, selection and interaction per sector as a pivot shaded by contribution. (compose b5d59089)

use ely_nsh_base::{PanelVariant, PivotTableVariant, panel, pivot_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PerformanceAttribution`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PerformanceAttributionProps {
    /// Sector names.
    #[prop(default)]
    pub sectors: Prop<Vec<SharedString>>,
    /// Per sector: allocation, selection and interaction, in basis points.
    #[prop(default)]
    pub effects: Prop<Vec<Vec<f64>>>,
    /// Total excess return, as the caller writes it.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Heat or plain cells.
    #[prop(default)]
    pub variant: Prop<PerformanceAttributionVariant>,
}

/// The looks of [`PerformanceAttribution`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PerformanceAttributionVariant {
    /// Cells shaded by size.
    #[default]
    Heat,
    /// Plain cells.
    Plain,
}

/// What a [`PerformanceAttribution`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PerformanceAttributionEvent {
    /// A sector row was opened.
    #[args(index)]
    Select(u32),
}

/// excess return taken apart: allocation, selection and interaction per sector as a pivot shaded by contribution.
#[component]
pub fn PerformanceAttribution(props: PerformanceAttributionProps, cx: Scope<PerformanceAttributionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::PA_TITLE()).meta(props.total).variant(PanelVariant::Ruled)
                .child(
                    pivot_table().label(copy::PA_TITLE()).row_field(copy::PA_SECTOR()).column_field(copy::PA_EFFECT()).rows(props.sectors).values(props.effects).total(copy::PA_TOTAL())
                        .columns(ely_nsh_base::copy::parts(copy::PA_EFFECTS()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { PerformanceAttributionVariant::Heat => PivotTableVariant::Heat, PerformanceAttributionVariant::Plain => PivotTableVariant::Plain }))
                        .on_select(move |i: &u32| cx.emit(PerformanceAttributionEvent::Select(*i)))
                )
        })
    })
}
