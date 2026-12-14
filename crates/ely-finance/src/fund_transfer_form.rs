//! 0457 FundTransferForm: moving money in or out: direction, bank account and amount, when it lands and what it costs listed before it is sent. (compose b5d59089)

use ely_nsh_base::{DescriptionListVariant, FormVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, SelectItem, Size, description_list, form, number_field, segmented_control, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FundTransferForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FundTransferFormProps {
    /// Linked bank accounts.
    #[prop(default)]
    pub banks: Prop<Vec<SharedString>>,
    /// Withdrawable cash.
    #[prop(default)]
    pub available: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<FundTransferFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FundTransferForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FundTransferFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`FundTransferForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FundTransferFormEvent {
    /// The transfer was sent.
    #[args(direction, bank, amount)]
    Submit(u32, u32, f64),
}

/// moving money in or out: direction, bank account and amount, when it lands and what it costs listed before it is sent.
#[component]
pub fn FundTransferForm(props: FundTransferFormProps, cx: Scope<FundTransferFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let direction = signal(0u32);
            let bank = signal(Option::<SharedString>::None);
            let amount = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = move || props.banks.with(|b| b.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let over = move || direction.get() == 1 && amount.get() > props.available.get();
            form().title(copy::FT_TITLE()).submit(copy::FT_SEND())
                .invalid(Prop::bind(move || over() || bank.get().is_none())).message(Prop::bind(move || SharedString::from(if over() { copy::FT_OVER() } else if bank.get().is_none() { copy::FT_PICK() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { FundTransferFormVariant::Sheet => FormVariant::Sheet, FundTransferFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(FundTransferFormEvent::Submit(direction.get(), bank.with(|b| b.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), amount.get())))
                .child(
                    segmented_control().label(copy::FT_DIRECTION()).items(split(copy::FT_DIRECTIONS())).value(Prop::bind(move || direction.get())).variant(SegmentedControlVariant::Solid).size(props.size)
                        .on_change(move |i: &u32| direction.set(*i))
                )
                .child(
                    select().label(copy::FT_BANK()).items(Prop::bind(items)).value(Prop::bind(move || bank.get())).placeholder(copy::FT_PICK()).size(props.size)
                        .on_change(move |v: &String| bank.set(Some(v.clone().into())))
                )
                .child(
                    number_field().label(copy::FT_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    description_list().title(copy::FT_TERMS()).terms(split(copy::FT_TERM_NAMES())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![SharedString::from(ely_nsh_base::copy::parts(copy::FT_ARRIVAL()).into_iter().nth(direction.get() as usize).unwrap_or_default().to_owned()), SharedString::from(copy::FT_FREE()), format!("{:.2}", props.available.get()).into()]))
                )
        })
    })
}
