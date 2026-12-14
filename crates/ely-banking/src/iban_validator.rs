//! 0502 IbanValidator: an IBAN checked as it is typed: a lamp for the mod-97 check, the country, check digits and bank code read out of it. (compose 4b766c6f)

use ely_nsh_base::{DescriptionListVariant, LedIndicatorVariant, Size, StackVariant, description_list, led_indicator, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IbanValidator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IbanValidatorProps {
    /// The IBAN to start with.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Ruled or celled breakdown.
    #[prop(default)]
    pub variant: Prop<IbanValidatorVariant>,
    /// The field's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`IbanValidator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IbanValidatorVariant {
    /// Ruled rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`IbanValidator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IbanValidatorEvent {
    /// A valid IBAN was entered, without spaces.
    #[args(iban)]
    Valid(String),
}

/// an IBAN checked as it is typed: a lamp for the mod-97 check, the country, check digits and bank code read out of it.
#[component]
pub fn IbanValidator(props: IbanValidatorProps, cx: Scope<IbanValidatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let typed = signal(String::new());
            effect(move || typed.set(props.value.get().to_string()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let compact = move || typed.with(|t| t.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_uppercase());
            let valid = move || {
                let iban = compact();
                let shaped = iban.len() >= 15 && iban.len() <= 34 && iban.chars().all(|c| c.is_ascii_alphanumeric()) && iban[..2].chars().all(|c| c.is_ascii_alphabetic());
                shaped && format!("{}{}", &iban[4..], &iban[..4]).chars().fold(0u32, |r, c| {
                    let n = c.to_digit(36).unwrap_or_default();
                    if n > 9 { (r * 100 + n) % 97 } else { (r * 10 + n) % 97 }
                }) == 1
            };
            let parts = move || { let iban = compact(); [0..2, 2..4, 4..8].into_iter().map(|r| SharedString::from(iban.get(r).unwrap_or_default().to_owned())).collect::<Vec<_>>() };
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::IV_LABEL()).placeholder(copy::IV_PLACEHOLDER()).value(Prop::bind(move || SharedString::from(typed.get()))).size(props.size)
                        .invalid(Prop::bind(move || !typed.with(String::is_empty) && !valid()))
                        .hint(Prop::bind(move || SharedString::from(if typed.with(String::is_empty) || valid() { copy::IV_HINT() } else { copy::IV_WRONG() })))
                        .on_change(move |v: &String| { typed.set(v.clone()); if valid() { cx.emit(IbanValidatorEvent::Valid(compact())) } })
                )
                .child(
                    led_indicator().label(copy::IV_CHECK()).lit(Prop::bind(valid)).on(copy::IV_PASS()).off(copy::IV_FAIL()).variant(LedIndicatorVariant::Signal)
                )
                .child(
                    description_list().title(copy::IV_PARTS()).terms(split(copy::IV_PART_NAMES())).details(Prop::bind(parts))
                        .variant(Prop::bind(move || match props.variant.get() { IbanValidatorVariant::Rows => DescriptionListVariant::Rows, IbanValidatorVariant::Cells => DescriptionListVariant::Cells }))
                )
        })
    })
}
