//! 0893 MedicationList: a patient's medicines, current or past with the count of each, each row swiped to pin, ask for a refill or stop it. (compose 7c58d73b)

use ely_nsh_base::{StackVariant, SwipeActionsVariant, segmented_nav, stack, swipe_actions};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MedicationList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MedicationListProps {
    /// The medicines with strength.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's dose and times.
    #[prop(default)]
    pub doses: Prop<Vec<SharedString>>,
    /// The indexes of medicines no longer taken.
    #[prop(default)]
    pub past: Prop<Vec<u32>>,
    /// Solid or plate actions.
    #[prop(default)]
    pub variant: Prop<MedicationListVariant>,
}

/// The looks of [`MedicationList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MedicationListVariant {
    /// Solid actions.
    #[default]
    Solid,
    /// Plate actions.
    Plates,
}

/// What a [`MedicationList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MedicationListEvent {
    /// A medicine was pinned.
    #[args(medicine)]
    Pin(u32),
    /// A refill was asked for.
    #[args(medicine)]
    Refill(u32),
    /// A medicine was stopped.
    #[args(medicine)]
    Stop(u32),
}

/// a patient's medicines, current or past with the count of each, each row swiped to pin, ask for a refill or stop it.
#[component]
pub fn MedicationList(props: MedicationListProps, cx: Scope<MedicationListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            let keep = move || props.names.with(|n| (0..n.len()).filter(|i| props.past.with(|p| p.contains(&(*i as u32))) == (view.get() == 1)).collect::<Vec<_>>());
            let at = move |i: &u32| keep().get(*i as usize).copied().unwrap_or(0) as u32;
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::ML_VIEW()).items(split(copy::ML_VIEWS())).current(Prop::bind(move || view.get())).on_change(move |i: &u32| view.set(*i))
                        .counts(Prop::bind(move || { let n = props.names.with(|n| n.len()); let p = props.past.with(|p| p.len()); vec![SharedString::from((n - p.min(n)).to_string()), SharedString::from(p.to_string())] }))
                )
                .child(
                    swipe_actions().label(copy::ML_LABEL()).labels(split(copy::ML_WORDS()))
                        .titles(Prop::bind(move || { let k = keep(); props.names.with(|n| k.iter().map(|i| n[*i].clone()).collect::<Vec<_>>()) }))
                        .details(Prop::bind(move || { let k = keep(); props.doses.with(|d| k.iter().map(|i| d.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { MedicationListVariant::Solid => SwipeActionsVariant::Solid, MedicationListVariant::Plates => SwipeActionsVariant::Plates }))
                        .on_pin(move |i: &u32| cx.emit(MedicationListEvent::Pin(at(i)))).on_export(move |i: &u32| cx.emit(MedicationListEvent::Refill(at(i)))).on_delete(move |i: &u32| cx.emit(MedicationListEvent::Stop(at(i))))
                )
        })
    })
}
