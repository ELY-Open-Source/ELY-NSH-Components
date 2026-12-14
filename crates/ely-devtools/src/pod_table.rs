//! 1239 PodTable: the pods in a cluster: a switch between namespaces, counts by phase, the pods as a table of name, phase, restarts and age, and a confirm to delete the chosen pod. (compose 849b3d11)

use ely_nsh_base::{DataTableVariant, InlineConfirmVariant, KpiStripVariant, Size, StackVariant, data_table, inline_confirm, kpi_strip, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PodTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PodTableProps {
    /// The namespaces.
    #[prop(default)]
    pub namespaces: Prop<Vec<SharedString>>,
    /// Each pod's namespace.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// The pods.
    #[prop(default)]
    pub pods: Prop<Vec<SharedString>>,
    /// Each pod: 0 running, 1 pending, 2 failed.
    #[prop(default)]
    pub phases: Prop<Vec<u32>>,
    /// How often each restarted.
    #[prop(default)]
    pub restarts: Prop<Vec<u32>>,
    /// How old each is.
    #[prop(default)]
    pub ages: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<PodTableVariant>,
}

/// The looks of [`PodTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PodTableVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`PodTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PodTableEvent {
    /// A pod's delete was confirmed.
    #[args(pod)]
    Delete(u32),
}

/// the pods in a cluster: a switch between namespaces, counts by phase, the pods as a table of name, phase, restarts and age, and a confirm to delete the chosen pod.
#[component]
pub fn PodTable(props: PodTableProps, cx: Scope<PodTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let space = signal(0u32);
            let chosen = signal(None::<usize>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.owners.with(|o| props.pods.with(|p| (0..p.len()).filter(|i| o.get(*i).copied().unwrap_or(0) == space.get()).collect::<Vec<_>>()));
            let phase = move |k: u32| props.phases.with(|f| keep().into_iter().filter(|i| f.get(*i).copied().unwrap_or(1) == k).count());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PT_SPACE()).items(props.namespaces).value(Prop::bind(move || space.get())).size(Size::Small).on_change(move |i: &u32| { space.set(*i); chosen.set(None) })
                )
                .child(
                    kpi_strip().label(copy::PT_PHASES()).items(split(copy::PT_PHASE_NAMES())).variant(KpiStripVariant::Strip)
                        .values(Prop::bind(move || (0..3).map(|k| SharedString::from(phase(k).to_string())).collect::<Vec<_>>()))
                )
                .child(
                    data_table().label(copy::PT_LABEL()).columns(split(copy::PT_COLUMNS())).empty(copy::PT_EMPTY()).sort(copy::PT_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.pods.with(|p| props.phases.with(|f| props.restarts.with(|r| props.ages.with(|a| keep().into_iter().map(|i| vec![p[i].clone(), SharedString::from(ely_nsh_base::copy::parts(copy::PT_PHASE_NAMES()).into_iter().nth(f.get(i).copied().unwrap_or(1).min(2) as usize).unwrap_or_default()), SharedString::from(r.get(i).copied().unwrap_or(0).to_string()), a.get(i).cloned().unwrap_or_default()]).collect::<Vec<_>>()))))))
                        .variant(Prop::bind(move || match props.variant.get() { PodTableVariant::Outline => DataTableVariant::Outline, PodTableVariant::Striped => DataTableVariant::Striped, PodTableVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| chosen.set(keep().get(*i as usize).copied()))
                )
                .child(
                    inline_confirm().action(copy::PT_DELETE()).prompt(copy::PT_ASK()).confirm(copy::PT_YES()).cancel(copy::PT_NO()).done(copy::PT_DONE()).variant(InlineConfirmVariant::Danger).size(Size::Small)
                        .on_confirm(move || { if let Some(i) = chosen.get() { cx.emit(PodTableEvent::Delete(i as u32)) } })
                )
        })
    })
}
