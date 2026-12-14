//! 2425 ComplaintForm: a complaint or suggestion: its kind, the department, what happened, an anonymous switch, and a phone number for a reply unless anonymous. (compose 13cd6e1b)

use ely_nsh_base::{FormVariant, SelectItem, TextAreaVariant, TextFieldVariant, form, segmented_control, select, switch, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ComplaintForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ComplaintFormProps {
    /// The departments.
    #[prop(default)]
    pub departments: Prop<Vec<SharedString>>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<ComplaintFormVariant>,
}

/// The looks of [`ComplaintForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ComplaintFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`ComplaintForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComplaintFormEvent {
    /// It was sent.
    #[args(kind, department, text, anonymous, phone)]
    Send(u32, u32, String, bool, String),
}

/// a complaint or suggestion: its kind, the department, what happened, an anonymous switch, and a phone number for a reply unless anonymous.
#[component]
pub fn ComplaintForm(props: ComplaintFormProps, cx: Scope<ComplaintFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kind = signal(0u32);
            let dept = signal(Option::<SharedString>::None);
            let words = signal(SharedString::default());
            let hidden = signal(false);
            let phone = signal(SharedString::default());
            let items = move || props.departments.with(|d| d.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let at = move || dept.with(|d| d.as_ref().and_then(|v| v.parse::<u32>().ok()));
            let missing = move || if words.get().trim().is_empty() { copy::CF_NEED_TEXT() } else if at().is_none() { copy::CF_NEED_DEPT() } else { SharedString::default() };
            form().title(copy::CF_TITLE()).submit(copy::CF_SEND())
                .invalid(Prop::bind(move || !missing().is_empty())).message(Prop::bind(move || SharedString::from(missing())))
                .variant(Prop::bind(move || match props.variant.get() { ComplaintFormVariant::Sheet => FormVariant::Sheet, ComplaintFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || if let (true, Some(d)) = (missing().is_empty(), at()) { cx.emit(ComplaintFormEvent::Send(kind.get(), d, words.get().to_string(), hidden.get(), phone.get().to_string())) })
                .child(
                    segmented_control().label(copy::CF_KIND()).items(split(copy::CF_KINDS())).value(Prop::bind(move || kind.get())).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    select().label(copy::CF_DEPT()).items(Prop::bind(items)).value(Prop::bind(move || dept.get())).placeholder(copy::CF_PICK()).on_change(move |v: &String| dept.set(Some(SharedString::from(v.clone()))))
                )
                .child(
                    text_area().label(copy::CF_TEXT()).value(Prop::bind(move || words.get())).placeholder(copy::CF_TEXT_HINT()).max(1000).variant(TextAreaVariant::Grow).on_change(move |v: &String| words.set(SharedString::from(v.clone())))
                )
                .child(
                    switch().label(copy::CF_HIDE()).hint(copy::CF_HIDE_HINT()).on(copy::CF_ON()).off(copy::CF_OFF()).checked(Prop::bind(move || hidden.get())).on_change(move |b: &bool| hidden.set(*b))
                )
                .child(
                    text_field().label(copy::CF_PHONE()).value(Prop::bind(move || phone.get())).placeholder(copy::CF_PHONE_HINT()).variant(TextFieldVariant::Phone).disabled(Prop::bind(move || hidden.get()))
                        .on_change(move |v: &String| phone.set(SharedString::from(v.clone())))
                )
        })
    })
}
