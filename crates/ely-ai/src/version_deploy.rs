//! 2614 VersionDeploy: shipping a workflow version: the version to ship with its notes, where it has got from draft to production, and keys held down to deploy or press to roll back. (compose 56501100)

use ely_nsh_base::{ButtonVariant, HoldButtonVariant, ListVariant, Size, StackVariant, StepIndicatorVariant, button, hold_button, list, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VersionDeploy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VersionDeployProps {
    /// The versions, newest first.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// Each version's notes.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// 0 draft, 1 staging, 2 production.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Stops or numbered.
    #[prop(default)]
    pub variant: Prop<VersionDeployVariant>,
}

/// The looks of [`VersionDeploy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VersionDeployVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`VersionDeploy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VersionDeployEvent {
    /// A version was deployed.
    #[args(version)]
    Deploy(u32),
    /// Roll back was pressed.
    Rollback,
}

/// shipping a workflow version: the version to ship with its notes, where it has got from draft to production, and keys held down to deploy or press to roll back.
#[component]
pub fn VersionDeploy(props: VersionDeployProps, cx: Scope<VersionDeployEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::VD_VERSIONS()).items(props.versions).descriptions(props.notes).empty(copy::VD_EMPTY()).variant(ListVariant::Rows).size(Size::Small).on_select(move |i: &u32| pick.set(*i))
                )
                .child(
                    step_indicator().items(split(copy::VD_STAGES())).value(props.stage).step_label(copy::VD_STEP()).complete(copy::VD_COMPLETE()).current(copy::VD_CURRENT()).upcoming(copy::VD_UPCOMING())
                        .variant(Prop::bind(move || match props.variant.get() { VersionDeployVariant::Stops => StepIndicatorVariant::Stops, VersionDeployVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::VD_ROLLBACK()).variant(ButtonVariant::Outline).on_press(move || cx.emit(VersionDeployEvent::Rollback))
                        )
                        .child(
                            hold_button().label(copy::VD_DEPLOY()).variant(HoldButtonVariant::Confirm).on_confirm(move || cx.emit(VersionDeployEvent::Deploy(pick.get_untracked())))
                        )
                )
        })
    })
}
