//! 0676 GiftCardPurchase: buying a gift card: the amount picked from presets or typed, who it is for, a note and the send date, the card drawn with the amount as you go. (compose bb3b4726)

use ely_nsh_base::{CardVariant, DatePickerVariant, FormVariant, NumberFieldVariant, NumberRange, TextAreaVariant, TextFieldVariant, card, date_picker, form, number_field, segmented_control, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GiftCardPurchase`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GiftCardPurchaseProps {
    /// The preset amounts.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<GiftCardPurchaseVariant>,
}

/// The looks of [`GiftCardPurchase`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GiftCardPurchaseVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`GiftCardPurchase`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GiftCardPurchaseEvent {
    /// The gift card was bought.
    #[args(amount, email)]
    Buy(f64, String),
}

/// buying a gift card: the amount picked from presets or typed, who it is for, a note and the send date, the card drawn with the amount as you go.
#[component]
pub fn GiftCardPurchase(props: GiftCardPurchaseProps, cx: Scope<GiftCardPurchaseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            effect(move || amount.set(props.amounts.with(|a| a.first().copied().unwrap_or_default())));
            let email = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let presets = move || props.amounts.with(|a| a.iter().map(|x| SharedString::from(format!("{x:.0}"))).collect::<Vec<_>>());
            form().title(copy::GP_TITLE()).submit(copy::GP_BUY())
                .variant(Prop::bind(move || match props.variant.get() { GiftCardPurchaseVariant::Sheet => FormVariant::Sheet, GiftCardPurchaseVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(GiftCardPurchaseEvent::Buy(amount.get(), email.get())))
                .child(
                    card().title(copy::GP_CARD()).variant(CardVariant::Ink).body(Prop::bind(move || SharedString::from(format!("{:.2} {}", amount.get(), props.currency.get()))))
                )
                .child(
                    segmented_control().label(copy::GP_AMOUNT()).items(Prop::bind(presets))
                        .value(Prop::bind(move || props.amounts.with(|a| a.iter().position(|x| *x == amount.get()).unwrap_or(a.len()) as u32)))
                        .on_change(move |i: &u32| amount.set(props.amounts.with(|a| a.get(*i as usize).copied().unwrap_or_default())))
                )
                .child(
                    number_field().label(copy::GP_OTHER()).value(Prop::bind(move || amount.get())).units(Prop::bind(move || vec![props.currency.get()])).variant(NumberFieldVariant::Currency)
                        .range(NumberRange::new(5.0, 500.0, 5.0)).on_change(move |x: &f64| amount.set(*x))
                )
                .child(
                    text_field().label(copy::GP_TO()).variant(TextFieldVariant::Email).on_change(move |v: &String| email.set(v.clone()))
                )
                .child(
                    text_area().label(copy::GP_NOTE()).placeholder(copy::GP_NOTE_HINT()).max(200).variant(TextAreaVariant::Fixed)
                )
                .child(
                    date_picker().label(copy::GP_SEND()).keys(split(copy::GP_KEYS())).weekdays(split(copy::GP_WEEKDAYS())).months(split(copy::GP_MONTHS())).variant(DatePickerVariant::Single)
                )
        })
    })
}
