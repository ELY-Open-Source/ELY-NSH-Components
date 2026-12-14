//! 1830 CurrencyConverter: changing money: the amount in one currency, the currencies from and to with a swap key, the amount it makes, and the rate used. (compose f117ead0)

use ely_nsh_base::{CaptionVariant, DropdownMenuVariant, IconButtonVariant, IconGlyph, NumberDisplayVariant, Size, StackVariant, caption, dropdown_menu, icon_button, input_affix, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CurrencyConverter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CurrencyConverterProps {
    /// The currency codes.
    #[prop(default)]
    pub currencies: Prop<Vec<SharedString>>,
    /// Each currency's units for one of the first.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// The amount to change.
    #[prop(default)]
    pub amount: Prop<f64>,
    /// A plain or signed result.
    #[prop(default)]
    pub variant: Prop<CurrencyConverterVariant>,
}

/// The looks of [`CurrencyConverter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CurrencyConverterVariant {
    /// A plain result.
    #[default]
    Plain,
    /// A signed result.
    Delta,
}

/// What a [`CurrencyConverter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurrencyConverterEvent {
    /// The result changed.
    #[args(result)]
    Change(f64),
}

/// changing money: the amount in one currency, the currencies from and to with a swap key, the amount it makes, and the rate used.
#[component]
pub fn CurrencyConverter(props: CurrencyConverterProps, cx: Scope<CurrencyConverterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let from = signal(0u32);
            let to = signal(1u32);
            let sum = signal(props.amount.get_untracked());
            effect(move || sum.set(props.amount.get()));
            let cur = move |i: u32| props.currencies.with(|c| c.get(i as usize).cloned().unwrap_or_default());
            let rate = move || props.rates.with(|r| { let a = r.get(from.get() as usize).copied().unwrap_or(1.0); let b = r.get(to.get() as usize).copied().unwrap_or(1.0); if a == 0.0 { 0.0 } else { b / a } });
            stack().variant(StackVariant::Column)
                .child(
                    input_affix().label(copy::CV_AMOUNT()).value(Prop::bind(move || SharedString::from(sum.get().to_string()))).suffix(Prop::bind(move || cur(from.get())))
                        .on_change(move |v: &String| { sum.set(v.parse().unwrap_or(0.0)); cx.emit(CurrencyConverterEvent::Change(sum.get_untracked() * rate())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::CV_FROM()).trigger(Prop::bind(move || cur(from.get()))).items(props.currencies).value(Prop::bind(move || from.get())).checked(copy::CV_CHECKED()).variant(DropdownMenuVariant::Field)
                                .on_change(move |i: &u32| from.set(*i))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::CV_SWAP()).variant(IconButtonVariant::Quiet).on_press(move || { let a = from.get_untracked(); from.set(to.get_untracked()); to.set(a) })
                        )
                        .child(
                            dropdown_menu().label(copy::CV_TO()).trigger(Prop::bind(move || cur(to.get()))).items(props.currencies).value(Prop::bind(move || to.get())).checked(copy::CV_CHECKED()).variant(DropdownMenuVariant::Field)
                                .on_change(move |i: &u32| to.set(*i))
                        )
                )
                .child(
                    number_display().label(copy::CV_RESULT()).value(Prop::bind(move || sum.get() * rate())).decimals(2u32).unit(Prop::bind(move || cur(to.get()))).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { CurrencyConverterVariant::Plain => NumberDisplayVariant::Plain, CurrencyConverterVariant::Delta => NumberDisplayVariant::Delta }))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::CV_RATE().replace("{from}", &cur(from.get())).replace("{rate}", &format!("{:.4}", rate())).replace("{to}", &cur(to.get()))))).variant(CaptionVariant::Note)
                )
        })
    })
}
