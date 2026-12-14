//! 0500 RecurringTransferForm: a standing order: the payee and amount, how often as cards, the first date and how many times it runs. (compose 4b766c6f)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, SelectItem, Size, date_picker, form, number_field, radio_group, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecurringTransferForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecurringTransferFormProps {
    /// The saved payees.
    #[prop(default)]
    pub payees: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<RecurringTransferFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`RecurringTransferForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecurringTransferFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`RecurringTransferForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecurringTransferFormEvent {
    /// The standing order was set.
    #[args(payee, amount, frequency, start, times)]
    Submit(u32, f64, u32, String, u32),
}

/// a standing order: the payee and amount, how often as cards, the first date and how many times it runs.
#[component]
pub fn RecurringTransferForm(props: RecurringTransferFormProps, cx: Scope<RecurringTransferFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let payee = signal(Option::<SharedString>::None);
            let amount = signal(0.0f64);
            let every = signal(2u32);
            let start = signal(String::new());
            let times = signal(12.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.payees.with(|p| p.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let missing = move || payee.with(Option::is_none) || amount.get() <= 0.0 || start.with(String::is_empty);
            form().title(copy::RF_TITLE()).submit(copy::RF_SET())
                .invalid(Prop::bind(missing)).message(Prop::bind(move || SharedString::from(if missing() { copy::RF_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { RecurringTransferFormVariant::Sheet => FormVariant::Sheet, RecurringTransferFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(RecurringTransferFormEvent::Submit(payee.with(|p| p.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), amount.get(), every.get(), start.get(), times.get() as u32)))
                .child(
                    select().label(copy::RF_PAYEE()).items(Prop::bind(items)).value(Prop::bind(move || payee.get())).placeholder(copy::RF_PAYEE_PICK()).size(props.size)
                        .on_change(move |v: &String| payee.set(Some(v.clone().into())))
                )
                .child(
                    number_field().label(copy::RF_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e9, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    radio_group().label(copy::RF_EVERY()).items(split(copy::RF_EVERIES())).hints(split(copy::RF_EVERY_HINTS())).value(Prop::bind(move || every.get())).variant(RadioGroupVariant::Card).size(props.size)
                        .on_change(move |i: &u32| every.set(*i))
                )
                .child(
                    date_picker().label(copy::RF_START()).value(Prop::bind(move || SharedString::from(start.get()))).keys(split(copy::RF_KEYS())).weekdays(split(copy::RF_WEEKDAYS())).months(split(copy::RF_MONTHS())).size(props.size)
                        .on_change(move |v: &String| start.set(v.clone()))
                )
                .child(
                    number_field().label(copy::RF_TIMES()).value(Prop::bind(move || times.get())).range(NumberRange::new(1.0, 120.0, 1.0)).variant(NumberFieldVariant::Stepper).size(props.size)
                        .on_change(move |v: &f64| times.set(*v))
                )
        })
    })
}
