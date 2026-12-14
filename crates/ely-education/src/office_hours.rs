//! 1004 OfficeHours: a teacher's open hours: the week with the slots and who booked them, a switch to take bookings, and the meeting link with a key to copy it. (compose 0ca0a536)

use ely_nsh_base::{CodeVariant, CopyButtonVariant, Size, StackVariant, WeekViewVariant, code, copy_button, stack, switch, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OfficeHours`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OfficeHoursProps {
    /// The first day shown, `2026-12-14`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each slot: day, from, to, who booked, topic.
    #[prop(default)]
    pub slots: Prop<Vec<Vec<SharedString>>>,
    /// The meeting link.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Bookings are being taken.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Week or day.
    #[prop(default)]
    pub variant: Prop<OfficeHoursVariant>,
}

/// The looks of [`OfficeHours`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OfficeHoursVariant {
    /// The week.
    #[default]
    Week,
    /// One day.
    Day,
}

/// What a [`OfficeHours`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OfficeHoursEvent {
    /// A slot was opened.
    #[args(slot)]
    Select(u32),
    /// Taking bookings was switched.
    #[args(open)]
    Bookings(bool),
}

/// a teacher's open hours: the week with the slots and who booked them, a switch to take bookings, and the meeting link with a key to copy it.
#[component]
pub fn OfficeHours(props: OfficeHoursProps, cx: Scope<OfficeHoursEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            switch().label(copy::OH_TAKING()).on(copy::OH_ON()).off(copy::OH_OFF()).checked(props.open).size(Size::Small).on_change(move |v: &bool| cx.emit(OfficeHoursEvent::Bookings(*v)))
                        )
                        .child(
                            code().text(props.link).variant(CodeVariant::Muted)
                        )
                        .child(
                            copy_button().value(props.link).label(copy::OH_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
                .child(
                    week_view().label(copy::OH_LABEL()).start(props.start).events(props.slots).weekdays(split(copy::OH_WEEKDAYS())).now(copy::OH_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { OfficeHoursVariant::Week => WeekViewVariant::Week, OfficeHoursVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| cx.emit(OfficeHoursEvent::Select(*i)))
                )
        })
    })
}
