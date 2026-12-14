//! 0464 BeneficiaryForm: a beneficiary: name, relationship, birth date and share of the account, the share checked against what is left. (compose b5d59089)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, SelectItem, Size, date_picker, form, number_field, select, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BeneficiaryForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BeneficiaryFormProps {
    /// The share not yet allocated, percent.
    #[prop(default)]
    pub left: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<BeneficiaryFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`BeneficiaryForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BeneficiaryFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`BeneficiaryForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BeneficiaryFormEvent {
    /// The beneficiary was saved.
    #[args(name, relationship, born, share)]
    Submit(SharedString, SharedString, SharedString, f64),
}

/// a beneficiary: name, relationship, birth date and share of the account, the share checked against what is left.
#[component]
pub fn BeneficiaryForm(props: BeneficiaryFormProps, cx: Scope<BeneficiaryFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(SharedString::default());
            let relation = signal(Option::<SharedString>::None);
            let born = signal(SharedString::default());
            let share = signal(0.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let relations = ely_nsh_base::copy::parts(copy::BF_RELATIONS()).into_iter().map(|r| SelectItem::new(r.clone(), r)).collect::<Vec<_>>();
            let over = move || share.get() > props.left.get();
            form().title(copy::BF_TITLE()).submit(copy::BF_SAVE())
                .invalid(Prop::bind(move || over() || name.with(|n| n.is_empty()))).message(Prop::bind(move || SharedString::from(if over() { copy::BF_OVER() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { BeneficiaryFormVariant::Sheet => FormVariant::Sheet, BeneficiaryFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(BeneficiaryFormEvent::Submit(name.get(), relation.get().unwrap_or_default(), born.get(), share.get())))
                .child(
                    text_field().label(copy::BF_NAME()).value(Prop::bind(move || name.get())).placeholder(copy::BF_NAME_HINT()).size(props.size).on_change(move |v: &String| name.set(v.clone().into()))
                )
                .child(
                    select().label(copy::BF_RELATION()).items(relations).value(Prop::bind(move || relation.get())).placeholder(copy::BF_PICK()).size(props.size).on_change(move |v: &String| relation.set(Some(v.clone().into())))
                )
                .child(
                    date_picker().label(copy::BF_BORN()).value(Prop::bind(move || born.get())).keys(split(copy::BF_KEYS())).weekdays(split(copy::BF_WEEKDAYS())).months(split(copy::BF_MONTHS())).size(props.size)
                        .on_change(move |d: &String| born.set(d.clone().into()))
                )
                .child(
                    number_field().label(copy::BF_SHARE()).hint(Prop::bind(move || SharedString::from(copy::BF_LEFT().replace("{n}", &format!("{:.0}", props.left.get())))))
                        .value(Prop::bind(move || share.get())).range(NumberRange::new(0.0, 100.0, 1.0)).variant(NumberFieldVariant::Percent).size(props.size)
                        .on_change(move |v: &f64| share.set(*v))
                )
        })
    })
}
