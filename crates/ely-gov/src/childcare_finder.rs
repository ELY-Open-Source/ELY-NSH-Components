//! 2517 ChildcareFinder: finding childcare: filters for age, hours and fees, and the centres that match with their places free. (compose 5fb7f096)

use ely_nsh_base::{FilterPanelVariant, StackVariant, filter_panel, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChildcareFinder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChildcareFinderProps {
    /// The centres that match.
    #[prop(default)]
    pub centres: Prop<Vec<SharedString>>,
    /// Each centre's ages, hours and places free.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// A sheet or a rail of filters.
    #[prop(default)]
    pub variant: Prop<ChildcareFinderVariant>,
}

/// The looks of [`ChildcareFinder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChildcareFinderVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A rail.
    Rail,
}

/// What a [`ChildcareFinder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChildcareFinderEvent {
    /// Filters were applied.
    #[args(filters)]
    Apply(Vec<String>),
    /// A centre was opened.
    #[args(centre)]
    Open(u32),
}

/// finding childcare: filters for age, hours and fees, and the centres that match with their places free.
#[component]
pub fn ChildcareFinder(props: ChildcareFinderProps, cx: Scope<ChildcareFinderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    filter_panel().title(copy::CH_FILTERS()).groups(split(copy::CH_GROUPS())).options(split(copy::CH_OPTIONS())).apply(copy::CH_APPLY()).reset(copy::CH_RESET()).results(Prop::bind(move || props.centres.with(|c| c.len() as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { ChildcareFinderVariant::Sheet => FilterPanelVariant::Sheet, ChildcareFinderVariant::Rail => FilterPanelVariant::Rail }))
                        .on_apply(move |v: &Vec<String>| cx.emit(ChildcareFinderEvent::Apply(v.clone())))
                )
                .child(
                    list().label(copy::CH_CENTRES()).items(props.centres).descriptions(props.lines).empty(copy::CH_NONE())
                        .on_select(move |i: &u32| cx.emit(ChildcareFinderEvent::Open(*i)))
                )
        })
    })
}
