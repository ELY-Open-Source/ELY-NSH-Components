//! 0474 AccountClosureFlow: closing the account in three steps: why, where the assets go, then a held confirm; each step's fields swap in place. (compose b5d59089)

use ely_nsh_base::{CalloutVariant, FormWizardVariant, HoldButtonVariant, RadioGroupVariant, StackVariant, callout, form_wizard, hold_button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AccountClosureFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AccountClosureFlowProps {
    /// Where assets can be moved.
    #[prop(default)]
    pub destinations: Prop<Vec<SharedString>>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<AccountClosureFlowVariant>,
}

/// The looks of [`AccountClosureFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AccountClosureFlowVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`AccountClosureFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AccountClosureFlowEvent {
    /// Closing was confirmed.
    #[args(reason, destination)]
    Close(u32, u32),
}

/// closing the account in three steps: why, where the assets go, then a held confirm; each step's fields swap in place.
#[component]
pub fn AccountClosureFlow(props: AccountClosureFlowProps, cx: Scope<AccountClosureFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let reason = signal(0u32);
            let destination = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match step.get() {
                0 => radio_group().label(copy::AC_REASON()).items(split(copy::AC_REASONS())).value(Prop::bind(move || reason.get())).variant(RadioGroupVariant::List).on_change(move |i: &u32| reason.set(*i)).into_element(),
                1 => radio_group().label(copy::AC_DESTINATION()).items(props.destinations).value(Prop::bind(move || destination.get())).variant(RadioGroupVariant::Card).on_change(move |i: &u32| destination.set(*i)).into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(callout().title(copy::AC_FINAL()).body(copy::AC_FINAL_BODY()).variant(CalloutVariant::Warning))
                    .child(hold_button().label(copy::AC_HOLD()).variant(HoldButtonVariant::Erase).on_confirm(move || cx.emit(AccountClosureFlowEvent::Close(reason.get(), destination.get()))))
                    .into_element(),
            });
            form_wizard().steps(split(copy::AC_STEPS())).value(Prop::bind(move || step.get())).next(copy::AC_NEXT()).back(copy::AC_BACK()).finish(copy::AC_DONE()).step_label(copy::AC_STEP())
                .variant(Prop::bind(move || match props.variant.get() { AccountClosureFlowVariant::Stops => FormWizardVariant::Stops, AccountClosureFlowVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .child(fields)
        })
    })
}
