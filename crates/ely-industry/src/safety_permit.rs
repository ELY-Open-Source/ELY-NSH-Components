//! 2268 SafetyPermit: a permit to work: the permit number and the work, the hazards controlled to tick, until when it holds, the issuer's signature, and a key to issue it. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, DatePickerVariant, HeadingVariant, Size, StackVariant, button, checkbox_group, date_picker, heading, signature_pad, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyPermit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyPermitProps {
    /// The permit number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// The work allowed.
    #[prop(default)]
    pub work: Prop<SharedString>,
    /// Each hazard control.
    #[prop(default)]
    pub hazards: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<SafetyPermitVariant>,
}

/// The looks of [`SafetyPermit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyPermitVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`SafetyPermit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafetyPermitEvent {
    /// The permit was issued.
    #[args(controls)]
    Issue(Vec<String>),
}

/// a permit to work: the permit number and the work, the hazards controlled to tick, until when it holds, the issuer's signature, and a key to issue it.
#[component]
pub fn SafetyPermit(props: SafetyPermitProps, cx: Scope<SafetyPermitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            let signed = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.work).index(props.number).variant(HeadingVariant::Section)
                )
                .child(
                    checkbox_group().label(copy::SF_CONTROLS()).items(props.hazards).value(Prop::bind(move || ticked.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { SafetyPermitVariant::List => CheckboxGroupVariant::List, SafetyPermitVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    date_picker().label(copy::SF_UNTIL()).variant(DatePickerVariant::Time).size(Size::Small)
                )
                .child(
                    signature_pad().label(copy::SF_ISSUER()).prompt(copy::SF_SIGN()).clear(copy::SF_CLEAR()).undo(copy::SF_UNDO()).signed(copy::SF_SIGNED()).baseline(copy::SF_BASELINE()).on_change(move |n: &u32| signed.set(*n))
                )
                .child(
                    button().label(copy::SF_ISSUE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || signed.get() == 0 || ticked.with(|t| t.len()) < props.hazards.with(|h| h.len())))
                        .on_press(move || cx.emit(SafetyPermitEvent::Issue(ticked.get_untracked())))
                )
        })
    })
}
