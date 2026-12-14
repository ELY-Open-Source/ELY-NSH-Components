//! 1189 ApprovalGate: a deploy waiting for sign-off: what goes where and who asked, the approvers, a ring of approvals against those required, a comment, and keys to approve or reject. (compose 849b3d11)

use ely_nsh_base::{DescriptionListVariant, PanelVariant, Size, StackVariant, avatar_group, button_group, description_list, panel, progress_ring, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApprovalGate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApprovalGateProps {
    /// Environment, version, who asked.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Who may approve.
    #[prop(default)]
    pub approvers: Prop<Vec<SharedString>>,
    /// Approvals so far.
    #[prop(default)]
    pub approvals: Prop<u32>,
    /// Approvals needed.
    #[prop(default)]
    pub required: Prop<u32>,
    /// Ruled or ink.
    #[prop(default)]
    pub variant: Prop<ApprovalGateVariant>,
}

/// The looks of [`ApprovalGate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApprovalGateVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`ApprovalGate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApprovalGateEvent {
    /// The deploy was approved.
    #[args(comment)]
    Approve(String),
    /// The deploy was rejected.
    #[args(comment)]
    Reject(String),
}

/// a deploy waiting for sign-off: what goes where and who asked, the approvers, a ring of approvals against those required, a comment, and keys to approve or reject.
#[component]
pub fn ApprovalGate(props: ApprovalGateProps, cx: Scope<ApprovalGateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || if props.required.get() == 0 { 100.0 } else { (props.approvals.get() as f64 * 100.0 / props.required.get() as f64).min(100.0) };
            panel().title(copy::AG_TITLE()).meta(Prop::bind(move || SharedString::from(copy::AG_COUNT().replace("{n}", &props.approvals.get().to_string()).replace("{total}", &props.required.get().to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { ApprovalGateVariant::Ruled => PanelVariant::Ruled, ApprovalGateVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            description_list().title("").terms(split(copy::AG_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                        )
                        .child(
                            progress_ring().label(copy::AG_RING()).value(Prop::bind(share)).format(copy::AG_FORMAT()).size(Size::Small)
                        )
                )
                .child(
                    avatar_group().names(props.approvers).label(copy::AG_APPROVERS()).max(4).overflow(copy::AG_MORE()).more(copy::AG_MORE_SAY()).size(Size::Small)
                )
                .child(
                    text_area().label(copy::AG_NOTE()).placeholder(copy::AG_NOTE_HINT()).max(300).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button_group().label(copy::AG_DECIDE()).items(split(copy::AG_KEYS())).size(Size::Small)
                        .on_press(move |i: &u32| if *i == 0 { cx.emit(ApprovalGateEvent::Reject(note.get())) } else { cx.emit(ApprovalGateEvent::Approve(note.get())) })
                )
        })
    })
}
