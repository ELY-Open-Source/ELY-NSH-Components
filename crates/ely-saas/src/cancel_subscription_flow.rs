//! 1107 CancelSubscriptionFlow: cancelling a subscription in steps: why, an offer to stay, then a note to the team and a key held down to cancel at the period's end. (compose ffc44666)

use ely_nsh_base::{CardVariant, FormWizardVariant, HoldButtonVariant, RadioGroupVariant, Size, StackVariant, TextVariant, card, form_wizard, hold_button, radio_group, stack, text, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CancelSubscriptionFlow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CancelSubscriptionFlowProps {
    /// The reasons to pick from.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// The offer to stay.
    #[prop(default)]
    pub offer: Prop<SharedString>,
    /// When access ends.
    #[prop(default)]
    pub ends: Prop<SharedString>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<CancelSubscriptionFlowVariant>,
}

/// The looks of [`CancelSubscriptionFlow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CancelSubscriptionFlowVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`CancelSubscriptionFlow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CancelSubscriptionFlowEvent {
    /// The offer was taken.
    Stay,
    /// Cancelling was confirmed.
    #[args(reason, note)]
    Cancel(u32, String),
}

/// cancelling a subscription in steps: why, an offer to stay, then a note to the team and a key held down to cancel at the period's end.
#[component]
pub fn CancelSubscriptionFlow(props: CancelSubscriptionFlowProps, cx: Scope<CancelSubscriptionFlowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let reason = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match step.get() {
                0 => radio_group().label(copy::CS_WHY()).items(props.reasons.get()).value(reason.get()).variant(RadioGroupVariant::List).size(Size::Small).on_change(move |i: &u32| reason.set(*i)).into_element(),
                1 => card().title(copy::CS_OFFER()).body(props.offer.get()).action(copy::CS_STAY()).variant(CardVariant::Ink).on_action(move || cx.emit(CancelSubscriptionFlowEvent::Stay)).into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(text_area().label(copy::CS_NOTE()).placeholder(copy::CS_NOTE_HINT()).max(500).value(note.get()).on_change(move |v: &String| note.set(v.clone())))
                    .child(text().text(SharedString::from(copy::CS_ENDS().replace("{date}", &props.ends.get()))).variant(TextVariant::Muted))
                    .child(hold_button().label(copy::CS_HOLD()).variant(HoldButtonVariant::Erase).on_confirm(move || cx.emit(CancelSubscriptionFlowEvent::Cancel(reason.get(), note.get()))))
                    .into_element(),
            });
            form_wizard().steps(split(copy::CS_STEPS())).value(Prop::bind(move || step.get())).next(copy::CS_NEXT()).back(copy::CS_BACK()).finish(copy::CS_FINISH()).step_label(copy::CS_STEP())
                .variant(Prop::bind(move || match props.variant.get() { CancelSubscriptionFlowVariant::Stops => FormWizardVariant::Stops, CancelSubscriptionFlowVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .child(
                    fields
                )
        })
    })
}
