//! 0501 InternationalWireForm: a wire abroad in three steps: who receives it and their bank code, how much in which currency at what rate and fee, then a confirm. (compose 4b766c6f)

use ely_nsh_base::{CalloutVariant, DescriptionListVariant, FormWizardVariant, NumberFieldVariant, NumberRange, SelectItem, StackVariant, callout, checkbox, description_list, form_wizard, number_field, select, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InternationalWireForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InternationalWireFormProps {
    /// The currencies that can be sent.
    #[prop(default)]
    pub currencies: Prop<Vec<SharedString>>,
    /// Units of each currency per unit of the account's.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// The wire fee, in the account's currency.
    #[prop(default)]
    pub fee: Prop<f64>,
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<InternationalWireFormVariant>,
}

/// The looks of [`InternationalWireForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InternationalWireFormVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`InternationalWireForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InternationalWireFormEvent {
    /// The wire was sent.
    #[args(name, swift, amount, currency)]
    Send(String, String, f64, u32),
}

/// a wire abroad in three steps: who receives it and their bank code, how much in which currency at what rate and fee, then a confirm.
#[component]
pub fn InternationalWireForm(props: InternationalWireFormProps, cx: Scope<InternationalWireFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let name = signal(String::new());
            let swift = signal(String::new());
            let amount = signal(0.0f64);
            let currency = signal(Option::<SharedString>::None);
            let agreed = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move || currency.with(|c| c.as_ref().and_then(|v| v.parse::<u32>().ok()).unwrap_or_default());
            let rate = move || props.rates.with(|r| r.get(at() as usize).copied().unwrap_or_default());
            let items = move || props.currencies.with(|c| c.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let fields = dynamic(move || match step.get() {
                0 => stack().variant(StackVariant::Column)
                    .child(text_field().label(copy::IW_NAME()).value(name.get()).on_change(move |v: &String| name.set(v.clone())))
                    .child(text_field().label(copy::IW_SWIFT()).hint(copy::IW_SWIFT_HINT()).value(swift.get()).on_change(move |v: &String| swift.set(v.clone())))
                    .into_element(),
                1 => stack().variant(StackVariant::Column)
                    .child(select().label(copy::IW_CURRENCY()).items(items()).value(currency.get()).placeholder(copy::IW_CURRENCY_PICK()).on_change(move |v: &String| currency.set(Some(v.clone().into()))))
                    .child(number_field().label(copy::IW_AMOUNT()).value(amount.get()).range(NumberRange::new(0.0, 1e9, 0.01)).variant(NumberFieldVariant::Currency).on_change(move |v: &f64| amount.set(*v)))
                    .child(description_list().title(copy::IW_QUOTE()).terms(split(copy::IW_QUOTE_NAMES())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || vec![format!("{:.4}", rate()).into(), format!("{:.2}", props.fee.get()).into(), format!("{:.2}", amount.get() * rate()).into()])))
                    .into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(callout().title(copy::IW_CHECK()).body(copy::IW_CHECK_BODY()).variant(CalloutVariant::Note))
                    .child(checkbox().label(copy::IW_AGREE()).checked(agreed.get()).on_change(move |v: &bool| agreed.set(*v)))
                    .into_element(),
            });
            form_wizard().steps(split(copy::IW_STEPS())).value(Prop::bind(move || step.get())).next(copy::IW_NEXT()).back(copy::IW_BACK()).finish(copy::IW_SEND()).step_label(copy::IW_STEP())
                .variant(Prop::bind(move || match props.variant.get() { InternationalWireFormVariant::Stops => FormWizardVariant::Stops, InternationalWireFormVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || if agreed.get() { cx.emit(InternationalWireFormEvent::Send(name.get(), swift.get(), amount.get(), at())) })
                .child(fields)
        })
    })
}
