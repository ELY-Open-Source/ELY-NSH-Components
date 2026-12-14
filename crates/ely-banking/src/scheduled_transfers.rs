//! 0499 ScheduledTransfers: scheduled transfers on a calendar: a picked day lists what leaves on it; one is opened by its row. (compose 4b766c6f)

use ely_nsh_base::{CalendarVariant, ListVariant, StackVariant, calendar, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScheduledTransfers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScheduledTransfersProps {
    /// Date `2026-04-12`, payee and amount per transfer.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The day shown first, `2026-04-12`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Ruled or plain calendar.
    #[prop(default)]
    pub variant: Prop<ScheduledTransfersVariant>,
}

/// The looks of [`ScheduledTransfers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScheduledTransfersVariant {
    /// A ruled calendar.
    #[default]
    Ruled,
    /// A plain calendar.
    Plain,
}

/// What a [`ScheduledTransfers`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScheduledTransfersEvent {
    /// A transfer was opened, by its index among all rows.
    #[args(index)]
    Select(u32),
}

/// scheduled transfers on a calendar: a picked day lists what leaves on it; one is opened by its row.
#[component]
pub fn ScheduledTransfers(props: ScheduledTransfersProps, cx: Scope<ScheduledTransfersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let day = signal(SharedString::default());
            effect(move || day.set(props.value.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kept = move || props.rows.with(|r| r.iter().enumerate().filter(|(_, row)| row.first() == Some(&day.get())).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Fold)
                .child(
                    calendar().label(copy::ST_CALENDAR()).value(Prop::bind(move || day.get())).controls(split(copy::ST_CONTROLS())).weekdays(split(copy::ST_WEEKDAYS())).months(split(copy::ST_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { ScheduledTransfersVariant::Ruled => CalendarVariant::Ruled, ScheduledTransfersVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |d: &String| day.set(d.clone().into()))
                )
                .child(
                    list().label(copy::ST_LABEL()).empty(copy::ST_EMPTY()).variant(ListVariant::Rows)
                        .items(Prop::bind(move || props.rows.with(|r| kept().into_iter().map(|i| r[i].get(1).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.rows.with(|r| kept().into_iter().map(|i| r[i].get(2).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| cx.emit(ScheduledTransfersEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
        })
    })
}
