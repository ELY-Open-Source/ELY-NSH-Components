//! 0521 ReplaceCardForm: a replacement card: why, the address it goes to, how fast it ships and at what fee, with a note that a lost or stolen card stops now. (compose e926d1c2)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, FormVariant, RadioGroupVariant, Size, callout, description_list, form, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReplaceCardForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReplaceCardFormProps {
    /// The delivery address, one line each.
    #[prop(default)]
    pub address: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<ReplaceCardFormVariant>,
    /// The choices' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ReplaceCardForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReplaceCardFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`ReplaceCardForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReplaceCardFormEvent {
    /// The replacement was ordered.
    #[args(reason, delivery)]
    Submit(u32, u32),
}

/// a replacement card: why, the address it goes to, how fast it ships and at what fee, with a note that a lost or stolen card stops now.
#[component]
pub fn ReplaceCardForm(props: ReplaceCardFormProps, cx: Scope<ReplaceCardFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let reason = signal(0u32);
            let delivery = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::RX_TITLE()).submit(copy::RX_ORDER())
                .variant(Prop::bind(move || match props.variant.get() { ReplaceCardFormVariant::Sheet => FormVariant::Sheet, ReplaceCardFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(ReplaceCardFormEvent::Submit(reason.get(), delivery.get())))
                .child(
                    radio_group().label(copy::RX_REASON()).items(split(copy::RX_REASONS())).value(Prop::bind(move || reason.get())).variant(RadioGroupVariant::List).size(props.size)
                        .on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    callout().variant(CalloutVariant::Warning)
                        .title(Prop::bind(move || SharedString::from(if reason.get() < 2 { copy::RX_BLOCK() } else { copy::RX_KEEP() })))
                        .body(Prop::bind(move || SharedString::from(if reason.get() < 2 { copy::RX_BLOCK_BODY() } else { copy::RX_KEEP_BODY() })))
                )
                .child(
                    description_list().title(copy::RX_ADDRESS()).terms(split(copy::RX_ADDRESS_LINES())).details(props.address).variant(DescriptionListVariant::Rows)
                )
                .child(
                    radio_group().label(copy::RX_DELIVERY()).items(split(copy::RX_SPEEDS())).meta(split(copy::RX_FEES())).value(Prop::bind(move || delivery.get())).variant(RadioGroupVariant::Card).size(props.size)
                        .on_change(move |i: &u32| delivery.set(*i))
                )
        })
    })
}
