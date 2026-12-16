//! 1798 TrainSearch: searching trains: the stations from and to, the day and time, a switch for a return, a railcard, and a key to search. (compose cd2e5442)

use ely_nsh_base::{DatePickerVariant, FormVariant, SelectItem, SelectVariant, StackVariant, SwitchVariant, TimePickerVariant, date_picker, form, select, stack, switch, text_field, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrainSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrainSearchProps {
    /// Where from.
    #[prop(default)]
    pub from: Prop<SharedString>,
    /// Where to.
    #[prop(default)]
    pub to: Prop<SharedString>,
    /// The day, `2026-12-09`.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The time, `09:30`.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A return is wanted.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TrainSearchVariant>,
}

/// The looks of [`TrainSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrainSearchVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`TrainSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrainSearchEvent {
    /// Search was pressed: `from > to`.
    #[args(route)]
    Search(String),
}

/// searching trains: the stations from and to, the day and time, a switch for a return, a railcard, and a key to search.
#[component]
pub fn TrainSearch(props: TrainSearchProps, cx: Scope<TrainSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let cards = ely_nsh_base::copy::parts(copy::TN_CARDS()).into_iter().enumerate().map(|(i, c)| SelectItem::new(i.to_string(), c)).collect::<Vec<_>>();
            let start = signal(props.from.get_untracked().to_string());
            effect(move || start.set(props.from.get().to_string()));
            let end = signal(props.to.get_untracked().to_string());
            effect(move || end.set(props.to.get().to_string()));
            form().title(copy::TN_TITLE()).submit(copy::TN_SEARCH())
                .variant(Prop::bind(move || match props.variant.get() { TrainSearchVariant::Sheet => FormVariant::Sheet, TrainSearchVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TrainSearchEvent::Search(format!("{} > {}", start.get_untracked(), end.get_untracked()))))
                .child(
                    text_field().label(copy::TN_FROM()).value(props.from).placeholder(copy::TN_STATION()).on_change(move |v: &String| start.set(v.clone()))
                )
                .child(
                    text_field().label(copy::TN_TO()).value(props.to).placeholder(copy::TN_STATION()).on_change(move |v: &String| end.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            date_picker().label(copy::TN_DAY()).value(props.date).keys(split(copy::TN_KEYS())).weekdays(split(copy::TN_WEEKDAYS())).months(split(copy::TN_MONTHS())).variant(DatePickerVariant::Single)
                        )
                        .child(
                            time_picker().label(copy::TN_TIME()).value(props.time).variant(TimePickerVariant::Box)
                        )
                )
                .child(
                    switch().label(copy::TN_RETURN()).on(copy::TN_ON()).off(copy::TN_OFF()).checked(props.checked).variant(SwitchVariant::Dot)
                )
                .child(
                    select().label(copy::TN_RAILCARD()).items(cards).placeholder(copy::TN_NO_CARD()).clear(copy::TN_CLEAR()).variant(SelectVariant::Outline)
                )
        })
    })
}
