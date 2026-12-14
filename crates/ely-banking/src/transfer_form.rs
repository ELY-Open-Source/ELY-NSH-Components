//! 0494 TransferForm: sending money: the account it leaves, the payee, the amount checked against what is available, a note and when it goes. (compose 4b766c6f)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, SelectItem, Size, form, number_field, segmented_control, select, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransferForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransferFormProps {
    /// The accounts money can leave.
    #[prop(default)]
    pub accounts: Prop<Vec<SharedString>>,
    /// The saved payees.
    #[prop(default)]
    pub payees: Prop<Vec<SharedString>>,
    /// What the chosen account can send.
    #[prop(default)]
    pub available: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TransferFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TransferForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`TransferForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferFormEvent {
    /// The transfer was sent.
    #[args(account, payee, amount, note, when)]
    Submit(u32, u32, f64, String, u32),
}

/// sending money: the account it leaves, the payee, the amount checked against what is available, a note and when it goes.
#[component]
pub fn TransferForm(props: TransferFormProps, cx: Scope<TransferFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let from = signal(Option::<SharedString>::None);
            let to = signal(Option::<SharedString>::None);
            let amount = signal(0.0f64);
            let note = signal(String::new());
            let when = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let items = |list: Vec<SharedString>| list.into_iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n)).collect::<Vec<_>>();
            let index = |v: Option<SharedString>| v.and_then(|v| v.parse::<u32>().ok()).unwrap_or_default();
            let problem = move || if from.with(Option::is_none) || to.with(Option::is_none) { copy::TF_PICK() } else if amount.get() <= 0.0 { copy::TF_ZERO() } else if amount.get() > props.available.get() { copy::TF_OVER() } else { SharedString::default() };
            form().title(copy::TF_TITLE()).submit(copy::TF_SEND())
                .invalid(Prop::bind(move || !problem().is_empty())).message(Prop::bind(move || SharedString::from(problem())))
                .variant(Prop::bind(move || match props.variant.get() { TransferFormVariant::Sheet => FormVariant::Sheet, TransferFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TransferFormEvent::Submit(index(from.get()), index(to.get()), amount.get(), note.get(), when.get())))
                .child(
                    select().label(copy::TF_FROM()).items(Prop::bind(move || items(props.accounts.get()))).value(Prop::bind(move || from.get())).placeholder(copy::TF_FROM_PICK()).size(props.size)
                        .on_change(move |v: &String| from.set(Some(v.clone().into())))
                )
                .child(
                    select().label(copy::TF_TO()).items(Prop::bind(move || items(props.payees.get()))).value(Prop::bind(move || to.get())).placeholder(copy::TF_TO_PICK()).size(props.size)
                        .on_change(move |v: &String| to.set(Some(v.clone().into())))
                )
                .child(
                    number_field().label(copy::TF_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e9, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .hint(Prop::bind(move || SharedString::from(copy::TF_AVAILABLE().replace("{amount}", &format!("{:.2}", props.available.get())))))
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    text_field().label(copy::TF_NOTE()).placeholder(copy::TF_NOTE_HINT()).value(Prop::bind(move || SharedString::from(note.get()))).size(props.size)
                        .on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::TF_WHEN()).items(split(copy::TF_WHENS())).value(Prop::bind(move || when.get())).size(props.size)
                        .on_change(move |i: &u32| when.set(*i))
                )
        })
    })
}
