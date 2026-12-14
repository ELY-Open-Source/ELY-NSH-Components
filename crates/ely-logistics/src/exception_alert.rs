//! 0709 ExceptionAlert: a shipment gone wrong as an alert naming the kind of trouble, with the fixes to choose between and a key to apply one; dismissed, it folds away. (compose ad5a89da)

use ely_nsh_base::{AlertVariant, ButtonVariant, StackVariant, alert, button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExceptionAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExceptionAlertProps {
    /// The trouble: 0 delay, 1 damage, 2 bad address, 3 held at customs.
    #[prop(default)]
    pub kind: Prop<u32>,
    /// What happened, as the carrier says.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// A warning or a danger alert.
    #[prop(default)]
    pub variant: Prop<ExceptionAlertVariant>,
}

/// The looks of [`ExceptionAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExceptionAlertVariant {
    /// A warning.
    #[default]
    Warning,
    /// A danger alert.
    Danger,
}

/// What a [`ExceptionAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExceptionAlertEvent {
    /// A fix was applied.
    #[args(fix)]
    Resolve(u32),
    /// The alert was dismissed.
    Dismiss,
}

/// a shipment gone wrong as an alert naming the kind of trouble, with the fixes to choose between and a key to apply one; dismissed, it folds away.
#[component]
pub fn ExceptionAlert(props: ExceptionAlertProps, cx: Scope<ExceptionAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let gone = signal(false);
            let fix = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let body = dynamic(move || if gone.get() { stack().into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(alert().title(split(copy::EA_KINDS()).get(props.kind.get() as usize).cloned().unwrap_or_default()).body(props.reason.get()).dismiss(copy::EA_DISMISS())
                        .variant(match props.variant.get() { ExceptionAlertVariant::Warning => AlertVariant::Warning, ExceptionAlertVariant::Danger => AlertVariant::Danger })
                        .on_dismiss(move || { gone.set(true); cx.emit(ExceptionAlertEvent::Dismiss) }))
                    .child(radio_group().label(copy::EA_FIX()).items(split(copy::EA_FIXES())).value(fix.get()).on_change(move |i: &u32| fix.set(*i)))
                    .child(button().label(copy::EA_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ExceptionAlertEvent::Resolve(fix.get()))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    body
                )
        })
    })
}
