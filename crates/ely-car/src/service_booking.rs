//! 1716 ServiceBooking: booking a service: the centre, the day, the work to do, and a key to book that spins while it sends. (compose eaaaed5c)

use ely_nsh_base::{CheckboxGroupVariant, LoadingButtonVariant, SelectItem, checkbox_group, date_picker, form_section, loading_button, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceBooking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceBookingProps {
    /// The service centres.
    #[prop(default)]
    pub centres: Prop<Vec<SharedString>>,
    /// The day chosen, 2026-05-14.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The booking is being sent.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A list or cards of work.
    #[prop(default)]
    pub variant: Prop<ServiceBookingVariant>,
}

/// The looks of [`ServiceBooking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceBookingVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ServiceBooking`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceBookingEvent {
    /// Book was pressed.
    #[args(centre, day, work)]
    Book(String, String, Vec<String>),
}

/// booking a service: the centre, the day, the work to do, and a key to book that spins while it sends.
#[component]
pub fn ServiceBooking(props: ServiceBookingProps, cx: Scope<ServiceBookingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let centre = signal(Option::<SharedString>::None);
            let day = signal(props.date.get_untracked());
            effect(move || day.set(props.date.get()));
            let work = signal(Vec::<SharedString>::new());
            form_section().title(copy::SB_TITLE()).description(copy::SB_BODY()).expanded(true)
                .child(
                    select().label(copy::SB_CENTRE()).placeholder(copy::SB_PICK()).items(Prop::bind(move || props.centres.get().into_iter().enumerate().map(|(i, c)| SelectItem::new(i.to_string(), c)).collect::<Vec<_>>())).value(Prop::bind(move || centre.get()))
                        .on_change(move |v: &String| centre.set(Some(v.clone().into())))
                )
                .child(
                    date_picker().label(copy::SB_DAY()).value(Prop::bind(move || day.get())).keys(split(copy::SB_KEYS())).weekdays(split(copy::SB_WEEKDAYS())).months(split(copy::SB_MONTHS())).on_change(move |v: &String| day.set(v.clone().into()))
                )
                .child(
                    checkbox_group().label(copy::SB_WORK()).items(split(copy::SB_JOBS())).value(Prop::bind(move || work.get()))
                        .variant(Prop::bind(move || match props.variant.get() { ServiceBookingVariant::List => CheckboxGroupVariant::List, ServiceBookingVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| work.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
                .child(
                    loading_button().label(copy::SB_BOOK()).loading(props.loading).variant(LoadingButtonVariant::Primary)
                        .on_press(move || cx.emit(ServiceBookingEvent::Book(centre.get().map(|c| c.to_string()).unwrap_or_default(), day.get().to_string(), work.get().iter().map(|w| w.to_string()).collect())))
                )
        })
    })
}
