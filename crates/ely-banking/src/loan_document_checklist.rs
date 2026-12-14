//! 0569 LoanDocumentChecklist: the papers a loan needs: a ring of how many are in, each one listed with its state, the picked one uploaded with a key. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, ListVariant, PanelVariant, ProgressRingVariant, Size, button, list, panel, progress_ring};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoanDocumentChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoanDocumentChecklistProps {
    /// Each paper's state: 0 needed, 1 sent, 2 accepted.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<LoanDocumentChecklistVariant>,
}

/// The looks of [`LoanDocumentChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoanDocumentChecklistVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`LoanDocumentChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoanDocumentChecklistEvent {
    /// Uploading a paper was asked for.
    #[args(index)]
    Upload(u32),
}

/// the papers a loan needs: a ring of how many are in, each one listed with its state, the picked one uploaded with a key.
#[component]
pub fn LoanDocumentChecklist(props: LoanDocumentChecklistProps, cx: Scope<LoanDocumentChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let done = move || props.states.with(|s| s.iter().filter(|v| **v == 2).count() as f64);
            panel().title(copy::LD_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    progress_ring().label(copy::LD_PROGRESS()).format(copy::LD_PERCENT()).size(Size::Small)
                        .value(Prop::bind(move || { let n = ely_nsh_base::copy::parts(copy::LD_PAPERS()).into_iter().count() as f64; if n > 0.0 { done() / n * 100.0 } else { 0.0 } }))
                        .variant(Prop::bind(move || match props.variant.get() { LoanDocumentChecklistVariant::Ticks => ProgressRingVariant::Ticks, LoanDocumentChecklistVariant::Segments => ProgressRingVariant::Segments }))
                )
                .child(
                    list().label(copy::LD_LIST()).items(split(copy::LD_PAPERS())).variant(ListVariant::Index)
                        .descriptions(Prop::bind(move || props.states.with(|s| s.iter().map(|v| SharedString::from(ely_nsh_base::copy::parts(copy::LD_STATES()).into_iter().nth(*v as usize).unwrap_or_default())).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| picked.set(*i))
                )
                .child(
                    button().label(copy::LD_UPLOAD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(LoanDocumentChecklistEvent::Upload(picked.get())))
                )
        })
    })
}
