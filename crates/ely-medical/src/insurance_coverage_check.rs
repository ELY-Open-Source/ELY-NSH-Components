//! 0911 InsuranceCoverageCheck: checking whether a medicine is covered: the medicine found by name, its tier, copay and quantity limit on a strip, and a warning when it needs prior authorisation. (compose 7c58d73b)

use ely_nsh_base::{CalloutVariant, KpiStripVariant, Size, StackVariant, callout, kpi_strip, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InsuranceCoverageCheck`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InsuranceCoverageCheckProps {
    /// The medicines.
    #[prop(default)]
    pub drugs: Prop<Vec<SharedString>>,
    /// Each one's tier.
    #[prop(default)]
    pub tiers: Prop<Vec<SharedString>>,
    /// Each one's copay.
    #[prop(default)]
    pub copays: Prop<Vec<SharedString>>,
    /// Each one's quantity limit.
    #[prop(default)]
    pub limits: Prop<Vec<SharedString>>,
    /// The indexes that need prior authorisation.
    #[prop(default)]
    pub prior: Prop<Vec<u32>>,
    /// Strip or ink.
    #[prop(default)]
    pub variant: Prop<InsuranceCoverageCheckVariant>,
}

/// The looks of [`InsuranceCoverageCheck`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InsuranceCoverageCheckVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// What a [`InsuranceCoverageCheck`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InsuranceCoverageCheckEvent {
    /// A medicine was picked.
    #[args(drug)]
    Pick(u32),
}

/// checking whether a medicine is covered: the medicine found by name, its tier, copay and quantity limit on a strip, and a warning when it needs prior authorisation.
#[component]
pub fn InsuranceCoverageCheck(props: InsuranceCoverageCheckProps, cx: Scope<InsuranceCoverageCheckEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let at = signal(None::<usize>);
            let keep = move || props.drugs.with(|d| (0..d.len()).filter(|i| { let q = query.with(|q| q.trim().to_lowercase()); q.is_empty() || d[*i].to_lowercase().contains(&q) }).collect::<Vec<_>>());
            let cell = move |v: Vec<SharedString>| at.get().and_then(|i| v.get(i).cloned()).unwrap_or_default();
            let warn = dynamic(move || if at.get().map(|i| props.prior.with(|p| p.contains(&(i as u32)))).unwrap_or(false) { callout().title(copy::IV_PRIOR()).body(copy::IV_PRIOR_BODY()).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::IV_SEARCH()).placeholder(copy::IV_PLACEHOLDER()).clear(copy::IV_CLEAR()).on_change(move |v: &String| query.set(v.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    list().label(copy::IV_RESULTS()).empty(copy::IV_NONE()).size(Size::Small)
                        .items(Prop::bind(move || { let k = keep(); props.drugs.with(|d| k.iter().map(|i| d[*i].clone()).collect::<Vec<_>>()) }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { at.set(Some(*x)); cx.emit(InsuranceCoverageCheckEvent::Pick(*x as u32)) } })
                )
                .child(
                    kpi_strip().label(copy::IV_COVERAGE()).items(split(copy::IV_FIELDS())).values(Prop::bind(move || vec![cell(props.tiers.get()), cell(props.copays.get()), cell(props.limits.get())]))
                        .variant(Prop::bind(move || match props.variant.get() { InsuranceCoverageCheckVariant::Strip => KpiStripVariant::Strip, InsuranceCoverageCheckVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    warn
                )
        })
    })
}
