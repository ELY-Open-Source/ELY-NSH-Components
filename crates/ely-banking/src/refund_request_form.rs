//! 0541 RefundRequestForm: asking for a refund: the items ticked, the reason, where the money goes back to as cards, and a note. (compose 4b766c6f)

use ely_nsh_base::{CheckboxGroupVariant, FormVariant, RadioGroupVariant, TextAreaVariant, checkbox_group, form, radio_group, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RefundRequestForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RefundRequestFormProps {
    /// The order's items.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each item's price, as the caller writes it.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<RefundRequestFormVariant>,
}

/// The looks of [`RefundRequestForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RefundRequestFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`RefundRequestForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RefundRequestFormEvent {
    /// The refund was asked for.
    #[args(items, reason, destination, note)]
    Submit(Vec<String>, u32, u32, String),
}

/// asking for a refund: the items ticked, the reason, where the money goes back to as cards, and a note.
#[component]
pub fn RefundRequestForm(props: RefundRequestFormProps, cx: Scope<RefundRequestFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            let reason = signal(0u32);
            let destination = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::RR_TITLE()).submit(copy::RR_SEND())
                .invalid(Prop::bind(move || ticked.with(Vec::is_empty))).message(Prop::bind(move || SharedString::from(if ticked.with(Vec::is_empty) { copy::RR_PICK() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { RefundRequestFormVariant::Sheet => FormVariant::Sheet, RefundRequestFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(RefundRequestFormEvent::Submit(ticked.get(), reason.get(), destination.get(), note.get())))
                .child(
                    checkbox_group().label(copy::RR_ITEMS()).items(props.items).meta(props.prices).variant(CheckboxGroupVariant::List)
                        .value(Prop::bind(move || ticked.with(|t| t.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    radio_group().label(copy::RR_REASON()).items(split(copy::RR_REASONS())).value(Prop::bind(move || reason.get())).variant(RadioGroupVariant::List)
                        .on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    radio_group().label(copy::RR_TO()).items(split(copy::RR_DESTINATIONS())).hints(split(copy::RR_DESTINATION_HINTS())).value(Prop::bind(move || destination.get())).variant(RadioGroupVariant::Card)
                        .on_change(move |i: &u32| destination.set(*i))
                )
                .child(
                    text_area().label(copy::RR_NOTE()).placeholder(copy::RR_NOTE_HINT()).max(400).variant(TextAreaVariant::Fixed).value(Prop::bind(move || SharedString::from(note.get())))
                        .on_change(move |v: &String| note.set(v.clone()))
                )
        })
    })
}
