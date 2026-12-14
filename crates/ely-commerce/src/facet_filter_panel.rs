//! 0611 FacetFilterPanel: the facets to narrow a search, each group's options ticked in place, applied with a key that says how many results they leave. (compose bb3b4726)

use ely_nsh_base::{FilterPanelVariant, filter_panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FacetFilterPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FacetFilterPanelProps {
    /// The facet names.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// Each facet's options, separated by ` / `.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// How many results the ticked options leave.
    #[prop(default)]
    pub results: Prop<u32>,
    /// A sheet or a rail.
    #[prop(default)]
    pub variant: Prop<FacetFilterPanelVariant>,
}

/// The looks of [`FacetFilterPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FacetFilterPanelVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A side rail.
    Rail,
}

/// What a [`FacetFilterPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FacetFilterPanelEvent {
    /// The ticked options changed.
    #[args(picked)]
    Change(Vec<String>),
    /// The options were applied.
    #[args(picked)]
    Apply(Vec<String>),
    /// The options were cleared.
    Reset,
}

/// the facets to narrow a search, each group's options ticked in place, applied with a key that says how many results they leave.
#[component]
pub fn FacetFilterPanel(props: FacetFilterPanelProps, cx: Scope<FacetFilterPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            filter_panel().title(copy::FF_TITLE()).groups(props.groups).options(props.options).apply(copy::FF_APPLY()).reset(copy::FF_RESET()).results(props.results)
                .variant(Prop::bind(move || match props.variant.get() { FacetFilterPanelVariant::Sheet => FilterPanelVariant::Sheet, FacetFilterPanelVariant::Rail => FilterPanelVariant::Rail }))
                .on_change(move |v: &Vec<String>| cx.emit(FacetFilterPanelEvent::Change(v.clone())))
                .on_apply(move |v: &Vec<String>| cx.emit(FacetFilterPanelEvent::Apply(v.clone())))
                .on_reset(move || cx.emit(FacetFilterPanelEvent::Reset))
        })
    })
}
