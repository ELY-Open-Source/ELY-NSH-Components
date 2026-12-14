//! 2311 ContingencyList: the N-1 study: each outage with the element it loads most and how far, all of them or only violations, each to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, PanelVariant, Size, data_table, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContingencyList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContingencyListProps {
    /// Each outage studied.
    #[prop(default)]
    pub outages: Prop<Vec<SharedString>>,
    /// The element each loads most.
    #[prop(default)]
    pub elements: Prop<Vec<SharedString>>,
    /// That element's loading, in percent.
    #[prop(default)]
    pub loading: Prop<Vec<f64>>,
    /// An outline or a ledger.
    #[prop(default)]
    pub variant: Prop<ContingencyListVariant>,
}

/// The looks of [`ContingencyList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContingencyListVariant {
    /// An outline.
    #[default]
    Outline,
    /// A ledger.
    Ledger,
}

/// What a [`ContingencyList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContingencyListEvent {
    /// An outage was opened.
    #[args(outage)]
    Study(u32),
}

/// the N-1 study: each outage with the element it loads most and how far, all of them or only violations, each to open.
#[component]
pub fn ContingencyList(props: ContingencyListProps, cx: Scope<ContingencyListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let show = signal(0u32);
            let shown = move || props.loading.with(|l| l.iter().enumerate().filter(|(_, v)| show.get() == 0 || **v > 100.0).map(|(i, _)| i).collect::<Vec<_>>());
            let cell = move |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            let rows = move || shown().into_iter().map(|i| vec![props.outages.with(|o| cell(o, i)), props.elements.with(|e| cell(e, i)),
              SharedString::from(format!("{:.0}%", props.loading.with(|l| l.get(i).copied().unwrap_or(0.0))))]).collect::<Vec<_>>();
            panel().title(copy::CL_TITLE()).meta(Prop::bind(move || SharedString::from(props.loading.with(|l| l.iter().filter(|v| **v > 100.0).count()).to_string()))).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::CL_SHOW()).items(split(copy::CL_FILTERS())).value(Prop::bind(move || show.get())).size(Size::Small).on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    data_table().label(copy::CL_TITLE()).columns(split(copy::CL_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CL_EMPTY()).sort(copy::CL_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { ContingencyListVariant::Outline => DataTableVariant::Outline, ContingencyListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(ContingencyListEvent::Study(*n as u32)) })
                )
        })
    })
}
