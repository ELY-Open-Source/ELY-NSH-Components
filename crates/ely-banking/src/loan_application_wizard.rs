//! 0553 LoanApplicationWizard: applying for a loan in four steps: what it is for, how much and how long, income and work, then a review of the answers and consent. (compose e926d1c2)

use ely_nsh_base::{DescriptionListVariant, FormWizardVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, SelectItem, Size, StackVariant, checkbox, description_list, form_wizard, number_field, radio_group, segmented_control, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoanApplicationWizard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoanApplicationWizardProps {
    /// Stops or numbered steps.
    #[prop(default)]
    pub variant: Prop<LoanApplicationWizardVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`LoanApplicationWizard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoanApplicationWizardVariant {
    /// Stops on a rail.
    #[default]
    Stops,
    /// Numbered steps.
    Numbered,
}

/// What a [`LoanApplicationWizard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoanApplicationWizardEvent {
    /// The application was sent.
    #[args(purpose, amount, term, income, work)]
    Submit(u32, f64, u32, f64, u32),
}

/// applying for a loan in four steps: what it is for, how much and how long, income and work, then a review of the answers and consent.
#[component]
pub fn LoanApplicationWizard(props: LoanApplicationWizardProps, cx: Scope<LoanApplicationWizardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let step = signal(0u32);
            let purpose = signal(0u32);
            let amount = signal(10000.0f64);
            let term = signal(1u32);
            let income = signal(0.0f64);
            let work = signal(Option::<SharedString>::None);
            let agreed = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let nth = |s: SharedString, i: u32| ely_nsh_base::copy::part(s, i as usize);
            let work_at = move || work.with(|w| w.as_ref().and_then(|v| v.parse::<u32>().ok()).unwrap_or_default());
            let works = ely_nsh_base::copy::parts(copy::LA_WORKS()).into_iter().enumerate().map(|(i, w)| SelectItem::new(i.to_string(), w)).collect::<Vec<_>>();
            let fields = dynamic(move || match step.get() {
                0 => radio_group().label(copy::LA_PURPOSE()).items(split(copy::LA_PURPOSES())).hints(split(copy::LA_PURPOSE_HINTS())).value(purpose.get()).variant(RadioGroupVariant::Card).size(props.size)
                    .on_change(move |i: &u32| purpose.set(*i)).into_element(),
                1 => stack().variant(StackVariant::Column)
                    .child(number_field().label(copy::LA_AMOUNT()).value(amount.get()).range(NumberRange::new(500.0, 1e6, 100.0)).variant(NumberFieldVariant::Currency).size(props.size).on_change(move |v: &f64| amount.set(*v)))
                    .child(segmented_control().label(copy::LA_TERM()).items(split(copy::LA_TERMS())).value(term.get()).size(props.size).on_change(move |i: &u32| term.set(*i)))
                    .into_element(),
                2 => stack().variant(StackVariant::Column)
                    .child(number_field().label(copy::LA_INCOME()).value(income.get()).range(NumberRange::new(0.0, 1e7, 100.0)).variant(NumberFieldVariant::Currency).size(props.size).on_change(move |v: &f64| income.set(*v)))
                    .child(select().label(copy::LA_WORK()).items(works.clone()).value(work.get()).placeholder(copy::LA_WORK_PICK()).size(props.size).on_change(move |v: &String| work.set(Some(v.clone().into()))))
                    .into_element(),
                _ => stack().variant(StackVariant::Column)
                    .child(description_list().title(copy::LA_REVIEW()).terms(split(copy::LA_REVIEW_NAMES())).variant(DescriptionListVariant::Rows)
                        .details(vec![nth(copy::LA_PURPOSES(), purpose.get()), format!("{:.2}", amount.get()).into(), nth(copy::LA_TERMS(), term.get()), format!("{:.2}", income.get()).into(), nth(copy::LA_WORKS(), work_at())]))
                    .child(checkbox().label(copy::LA_CONSENT()).hint(copy::LA_CONSENT_HINT()).checked(agreed.get()).on_change(move |v: &bool| agreed.set(*v)))
                    .into_element(),
            });
            form_wizard().steps(split(copy::LA_STEPS())).value(Prop::bind(move || step.get())).next(copy::LA_NEXT()).back(copy::LA_BACK()).finish(copy::LA_SUBMIT()).step_label(copy::LA_STEP())
                .variant(Prop::bind(move || match props.variant.get() { LoanApplicationWizardVariant::Stops => FormWizardVariant::Stops, LoanApplicationWizardVariant::Numbered => FormWizardVariant::Numbered }))
                .on_change(move |i: &u32| step.set(*i))
                .on_finish(move || if agreed.get() { cx.emit(LoanApplicationWizardEvent::Submit(purpose.get(), amount.get(), term.get(), income.get(), work_at())) })
                .child(
                    fields
                )
        })
    })
}
