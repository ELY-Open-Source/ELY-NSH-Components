//! 0529 TravelNoticeForm: telling the bank about a trip: the countries as tags, the dates as a range and a phone to reach while away. (compose e926d1c2)

use ely_nsh_base::{DatePickerVariant, FormVariant, Size, TextFieldVariant, date_picker, form, tag_input, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TravelNoticeForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TravelNoticeFormProps {
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TravelNoticeFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TravelNoticeForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TravelNoticeFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`TravelNoticeForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TravelNoticeFormEvent {
    /// The notice was sent.
    #[args(countries, dates, phone)]
    Submit(Vec<String>, String, String),
}

/// telling the bank about a trip: the countries as tags, the dates as a range and a phone to reach while away.
#[component]
pub fn TravelNoticeForm(props: TravelNoticeFormProps, cx: Scope<TravelNoticeFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let places = signal(Vec::<SharedString>::new());
            let dates = signal(String::new());
            let phone = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let missing = move || places.with(Vec::is_empty) || dates.with(String::is_empty);
            form().title(copy::TN_TITLE()).submit(copy::TN_SEND())
                .invalid(Prop::bind(missing)).message(Prop::bind(move || SharedString::from(if missing() { copy::TN_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { TravelNoticeFormVariant::Sheet => FormVariant::Sheet, TravelNoticeFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TravelNoticeFormEvent::Submit(places.with(|p| p.iter().map(|s| s.to_string()).collect()), dates.get(), phone.get())))
                .child(
                    tag_input().label(copy::TN_PLACES()).add(copy::TN_ADD()).placeholder(copy::TN_PLACEHOLDER()).remove(copy::TN_REMOVE()).tags(Prop::bind(move || places.get())).size(props.size)
                        .on_add(move |t: &String| places.update(|p| p.push(t.clone().into())))
                        .on_remove(move |i: &u32| places.update(|p| if (*i as usize) < p.len() { p.remove(*i as usize); }))
                )
                .child(
                    date_picker().label(copy::TN_DATES()).variant(DatePickerVariant::Range).value(Prop::bind(move || SharedString::from(dates.get()))).size(props.size)
                        .keys(split(copy::TN_KEYS())).weekdays(split(copy::TN_WEEKDAYS())).months(split(copy::TN_MONTHS()))
                        .on_change(move |v: &String| dates.set(v.clone()))
                )
                .child(
                    text_field().label(copy::TN_PHONE()).hint(copy::TN_PHONE_HINT()).variant(TextFieldVariant::Phone).value(Prop::bind(move || SharedString::from(phone.get()))).size(props.size)
                        .on_change(move |v: &String| phone.set(v.clone()))
                )
        })
    })
}
