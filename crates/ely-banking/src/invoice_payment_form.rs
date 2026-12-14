//! 0536 InvoicePaymentForm: paying an invoice: its number, issuer and due date listed, the amount due or part of it, the account and the day it is paid. (compose 4b766c6f)

use ely_nsh_base::{DescriptionListVariant, FormVariant, NumberFieldVariant, NumberRange, SelectItem, Size, date_picker, description_list, form, number_field, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InvoicePaymentForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InvoicePaymentFormProps {
    /// Number, issuer and due date, as the caller writes them.
    #[prop(default)]
    pub invoice: Prop<Vec<SharedString>>,
    /// The amount due.
    #[prop(default)]
    pub due: Prop<f64>,
    /// The accounts it can be paid from.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<InvoicePaymentFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`InvoicePaymentForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InvoicePaymentFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`InvoicePaymentForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InvoicePaymentFormEvent {
    /// The payment was scheduled.
    #[args(amount, account, date)]
    Submit(f64, u32, String),
}

/// paying an invoice: its number, issuer and due date listed, the amount due or part of it, the account and the day it is paid.
#[component]
pub fn InvoicePaymentForm(props: InvoicePaymentFormProps, cx: Scope<InvoicePaymentFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            effect(move || amount.set(props.due.get()));
            let account = signal(Option::<SharedString>::None);
            let date = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.accounts.with(|a| a.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let problem = move || if amount.get() <= 0.0 || amount.get() > props.due.get() { copy::IN_AMOUNT_WRONG() } else if account.with(Option::is_none) || date.with(String::is_empty) { copy::IN_MISSING() } else { SharedString::default() };
            form().title(copy::IN_TITLE()).submit(copy::IN_PAY())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { InvoicePaymentFormVariant::Sheet => FormVariant::Sheet, InvoicePaymentFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(InvoicePaymentFormEvent::Submit(amount.get(), account.with(|a| a.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), date.get())))
                .child(
                    description_list().title(copy::IN_INVOICE()).terms(split(copy::IN_TERMS())).details(props.invoice).variant(DescriptionListVariant::Cells)
                )
                .child(
                    number_field().label(copy::IN_AMOUNT()).hint(copy::IN_AMOUNT_HINT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e9, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    select().label(copy::IN_ACCOUNT()).items(Prop::bind(items)).value(Prop::bind(move || account.get())).placeholder(copy::IN_ACCOUNT_PICK()).size(props.size)
                        .on_change(move |v: &String| account.set(Some(v.clone().into())))
                )
                .child(
                    date_picker().label(copy::IN_DATE()).value(Prop::bind(move || SharedString::from(date.get()))).keys(split(copy::IN_KEYS())).weekdays(split(copy::IN_WEEKDAYS())).months(split(copy::IN_MONTHS())).size(props.size)
                        .on_change(move |v: &String| date.set(v.clone()))
                )
        })
    })
}
