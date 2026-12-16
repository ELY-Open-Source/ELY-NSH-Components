//! 2274 MusterStatus: the muster roll call: the share accounted for on a ring, the total, safe and missing counts, and each missing person to mark found. (compose 247baaca)

use ely_nsh_base::{ProgressRingVariant, Size, StackVariant, kpi_strip, list, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MusterStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MusterStatusProps {
    /// People on site.
    #[prop(default)]
    pub total: Prop<u32>,
    /// People at muster points.
    #[prop(default)]
    pub safe: Prop<u32>,
    /// Each person not yet found.
    #[prop(default)]
    pub missing: Prop<Vec<SharedString>>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<MusterStatusVariant>,
}

/// The looks of [`MusterStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MusterStatusVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// What a [`MusterStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MusterStatusEvent {
    /// A person was marked found.
    #[args(person)]
    Found(u32),
}

/// the muster roll call: the share accounted for on a ring, the total, safe and missing counts, and each missing person to mark found.
#[component]
pub fn MusterStatus(props: MusterStatusProps, cx: Scope<MusterStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::MU_ACCOUNTED()).format(copy::MU_PERCENT()).size(Size::Large)
                                .value(Prop::bind(move || { let t = props.total.get(); if t == 0 { 0.0 } else { props.safe.get() as f64 / t as f64 * 100.0 } }))
                                .variant(Prop::bind(move || match props.variant.get() { MusterStatusVariant::Ticks => ProgressRingVariant::Ticks, MusterStatusVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            kpi_strip().label(copy::MU_COUNTS()).items(split(copy::MU_TERMS()))
                                .values(Prop::bind(move || vec![SharedString::from(props.total.get().to_string()), SharedString::from(props.safe.get().to_string()), SharedString::from(props.missing.with(|m| m.len()).to_string())]))
                        )
                )
                .child(
                    list().label(copy::MU_MISSING()).items(props.missing).empty(copy::MU_ALL_FOUND()).size(Size::Small).on_select(move |i: &u32| cx.emit(MusterStatusEvent::Found(*i)))
                )
        })
    })
}
