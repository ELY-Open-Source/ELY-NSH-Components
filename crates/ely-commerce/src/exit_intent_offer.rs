//! 0683 ExitIntentOffer: an offer as the shopper turns to leave: a dialog with the cut, the code to copy, an email box to save it and a no-thanks key. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CopyButtonVariant, DialogVariant, HeadingVariant, MonoReadoutVariant, Size, StackVariant, TextFieldVariant, button, copy_button, dialog, heading, mono_readout, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExitIntentOffer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExitIntentOfferProps {
    /// Whether the offer is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The discount code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The cut, in percent.
    #[prop(default)]
    pub percent: Prop<u32>,
    /// An outlined or alarm dialog.
    #[prop(default)]
    pub variant: Prop<ExitIntentOfferVariant>,
}

/// The looks of [`ExitIntentOffer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExitIntentOfferVariant {
    /// An outlined dialog.
    #[default]
    Outline,
    /// A dialog ruled in the alarm color.
    Destructive,
}

/// What a [`ExitIntentOffer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExitIntentOfferEvent {
    /// The code was sent to an email.
    #[args(email)]
    Save(String),
    /// The offer was turned down.
    Close,
}

/// an offer as the shopper turns to leave: a dialog with the cut, the code to copy, an email box to save it and a no-thanks key.
#[component]
pub fn ExitIntentOffer(props: ExitIntentOfferProps, cx: Scope<ExitIntentOfferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let email = signal(String::new());
            dialog().open(props.open).title(copy::EI_TITLE()).size(Size::Small)
                .variant(Prop::bind(move || match props.variant.get() { ExitIntentOfferVariant::Outline => DialogVariant::Outline, ExitIntentOfferVariant::Destructive => DialogVariant::Destructive }))
                .on_close(move || cx.emit(ExitIntentOfferEvent::Close))
                .child(
                    heading().variant(HeadingVariant::Display).text(Prop::bind(move || SharedString::from(copy::EI_CUT().replace("{pct}", &props.percent.get().to_string()))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::EI_CODE()).value(props.code).variant(MonoReadoutVariant::Frame)
                        )
                        .child(
                            copy_button().value(props.code).label(copy::EI_COPY()).variant(CopyButtonVariant::Outline)
                        )
                )
                .child(
                    text_field().label(copy::EI_EMAIL()).variant(TextFieldVariant::Email).on_change(move |v: &String| email.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::EI_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ExitIntentOfferEvent::Save(email.get())))
                        )
                        .child(
                            button().label(copy::EI_NO()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(ExitIntentOfferEvent::Close))
                        )
                )
        })
    })
}
