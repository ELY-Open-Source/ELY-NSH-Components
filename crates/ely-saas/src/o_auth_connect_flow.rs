//! 1127 OAuthConnectFlow: granting an app access: the scopes it asks for ticked by the user, a wait while the provider answers, then connected or the reason it failed with a retry. (compose 3f0af7ff)

use ely_nsh_base::{AlertVariant, ButtonVariant, CalloutVariant, Size, SpinnerVariant, StackVariant, StepIndicatorVariant, TextVariant, alert, button, callout, checkbox_group, spinner, stack, step_indicator, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OAuthConnectFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OAuthConnectFlowProps {
    /// The app asking.
    #[prop(default)]
    pub app: Prop<SharedString>,
    /// The scopes it asks for.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// Where the flow is: 0 review, 1 waiting, 2 connected, 3 failed.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Why it failed.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<OAuthConnectFlowVariant>,
}

/// The looks of [`OAuthConnectFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OAuthConnectFlowVariant {
    /// Stops.
    #[default]
    Stops,
    /// Numbered.
    Numbered,
}

/// What a [`OAuthConnectFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OAuthConnectFlowEvent {
    /// The ticked scopes were granted.
    #[args(scopes)]
    Authorize(Vec<String>),
    /// Trying again was asked for.
    Retry,
    /// The flow was left.
    Cancel,
}

/// granting an app access: the scopes it asks for ticked by the user, a wait while the provider answers, then connected or the reason it failed with a retry.
#[component]
pub fn OAuthConnectFlow(props: OAuthConnectFlowProps, cx: Scope<OAuthConnectFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(None::<Vec<String>>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let granted = move || ticked.get().unwrap_or_else(|| props.scopes.get().iter().map(|s| s.to_string()).collect());
            let pane = dynamic(move || match props.stage.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(checkbox_group().label(SharedString::from(copy::OA_ASKS().replace("{app}", &props.app.get()))).items(props.scopes.get()).value(granted().into_iter().map(SharedString::from).collect::<Vec<_>>()).size(Size::Small).on_change(move |v: &Vec<String>| ticked.set(Some(v.clone()))))
                    .child(stack().variant(StackVariant::Row)
                        .child(button().label(copy::OA_CANCEL()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(OAuthConnectFlowEvent::Cancel)))
                        .child(button().label(copy::OA_ALLOW()).variant(ButtonVariant::Primary).on_press(move || cx.emit(OAuthConnectFlowEvent::Authorize(granted())))))
                    .into_element(),
                1 => stack().variant(StackVariant::Row).child(spinner().label(copy::OA_WAIT()).variant(SpinnerVariant::Dots)).child(text().text(copy::OA_WAIT_BODY()).variant(TextVariant::Muted)).into_element(),
                2 => callout().title(copy::OA_DONE()).body(SharedString::from(copy::OA_DONE_BODY().replace("{app}", &props.app.get()))).variant(CalloutVariant::Note).into_element(),
                _ => alert().title(copy::OA_FAILED()).body(props.error.get()).action(copy::OA_RETRY()).variant(AlertVariant::Danger).on_action(move || cx.emit(OAuthConnectFlowEvent::Retry)).into_element(),
            });
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(split(copy::OA_STEPS())).value(Prop::bind(move || props.stage.get().min(2))).step_label(copy::OA_STEP()).complete(copy::OA_COMPLETE()).current(copy::OA_CURRENT()).upcoming(copy::OA_UPCOMING()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { OAuthConnectFlowVariant::Stops => StepIndicatorVariant::Stops, OAuthConnectFlowVariant::Numbered => StepIndicatorVariant::Numbered }))
                )
                .child(
                    pane
                )
        })
    })
}
