//! 1469 ApprovalStatus: where the cut stands: the approval stages with the current one, and keys to approve or ask for changes. (compose dd463052)

use ely_nsh_base::{ButtonGroupVariant, Size, StackVariant, StepIndicatorVariant, button_group, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApprovalStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApprovalStatusProps {
    /// The current stage.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Stops or numbered stages.
    #[prop(default)]
    pub variant: Prop<ApprovalStatusVariant>,
}

/// The looks of [`ApprovalStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApprovalStatusVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered stages.
    Numbered,
}

/// What a [`ApprovalStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApprovalStatusEvent {
    /// A key was pressed: 0 ask for changes, 1 approve.
    #[args(decision)]
    Decide(u32),
}

/// where the cut stands: the approval stages with the current one, and keys to approve or ask for changes.
#[component]
pub fn ApprovalStatus(props: ApprovalStatusProps, cx: Scope<ApprovalStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::AS_STAGES())).value(props.stage).step_label(copy::AS_STEP()).complete(copy::AS_COMPLETE()).current(copy::AS_CURRENT()).upcoming(copy::AS_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { ApprovalStatusVariant::Stops => StepIndicatorVariant::Stops, ApprovalStatusVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    button_group().label(copy::AS_DECIDE()).items(split(copy::AS_KEYS())).variant(ButtonGroupVariant::Primary).size(Size::Small).on_press(move |k: &u32| cx.emit(ApprovalStatusEvent::Decide(*k)))
                )
        })
    })
}
