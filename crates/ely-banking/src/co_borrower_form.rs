//! 0568 CoBorrowerForm: a second borrower: name, email, how they are related, their income, and their consent to a credit check. (compose e926d1c2)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, SelectItem, Size, TextFieldVariant, checkbox, form, number_field, select, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CoBorrowerForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CoBorrowerFormProps {
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<CoBorrowerFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`CoBorrowerForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CoBorrowerFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`CoBorrowerForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CoBorrowerFormEvent {
    /// The co-borrower was added.
    #[args(name, email, relation, income)]
    Submit(String, String, u32, f64),
}

/// a second borrower: name, email, how they are related, their income, and their consent to a credit check.
#[component]
pub fn CoBorrowerForm(props: CoBorrowerFormProps, cx: Scope<CoBorrowerFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let email = signal(String::new());
            let relation = signal(Option::<SharedString>::None);
            let income = signal(0.0f64);
            let consent = signal(false);
            let relations = ely_nsh_base::copy::parts(copy::CW_RELATIONS()).into_iter().enumerate().map(|(i, r)| SelectItem::new(i.to_string(), r)).collect::<Vec<_>>();
            let problem = move || if name.with(String::is_empty) || !email.with(|e| e.contains('@')) || relation.with(Option::is_none) { copy::CW_MISSING() } else if !consent.get() { copy::CW_NEED_CONSENT() } else { SharedString::default() };
            form().title(copy::CW_TITLE()).submit(copy::CW_ADD())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { CoBorrowerFormVariant::Sheet => FormVariant::Sheet, CoBorrowerFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(CoBorrowerFormEvent::Submit(name.get(), email.get(), relation.with(|r| r.as_ref().and_then(|v| v.parse().ok()).unwrap_or_default()), income.get())))
                .child(
                    text_field().label(copy::CW_NAME()).value(Prop::bind(move || SharedString::from(name.get()))).size(props.size)
                        .on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    text_field().label(copy::CW_EMAIL()).variant(TextFieldVariant::Email).value(Prop::bind(move || SharedString::from(email.get()))).size(props.size)
                        .on_change(move |v: &String| email.set(v.clone()))
                )
                .child(
                    select().label(copy::CW_RELATION()).items(relations).value(Prop::bind(move || relation.get())).placeholder(copy::CW_RELATION_PICK()).size(props.size)
                        .on_change(move |v: &String| relation.set(Some(v.clone().into())))
                )
                .child(
                    number_field().label(copy::CW_INCOME()).value(Prop::bind(move || income.get())).range(NumberRange::new(0.0, 1e7, 100.0)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| income.set(*v))
                )
                .child(
                    checkbox().label(copy::CW_CONSENT()).hint(copy::CW_CONSENT_HINT()).checked(Prop::bind(move || consent.get())).size(props.size)
                        .on_change(move |v: &bool| consent.set(*v))
                )
        })
    })
}
