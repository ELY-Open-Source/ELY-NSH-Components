//! 0420 EarningsCalendar: upcoming earnings on an agenda by day, before or after the bell on each, a chip keeping only the watchlist's. (compose b5d59089)

use ely_nsh_base::{AgendaViewVariant, Size, StackVariant, agenda_view, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EarningsCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EarningsCalendarProps {
    /// Each report: its date (`2026-04-22`), from and to (`HH:MM`), company and timing.
    #[prop(default)]
    pub reports: Prop<Vec<Vec<SharedString>>>,
    /// The reports on the watchlist.
    #[prop(default)]
    pub watched: Prop<Vec<u32>>,
    /// Ruled or compact agenda.
    #[prop(default)]
    pub variant: Prop<EarningsCalendarVariant>,
}

/// The looks of [`EarningsCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EarningsCalendarVariant {
    /// A ruled agenda.
    #[default]
    Ruled,
    /// A compact agenda.
    Compact,
}

/// What a [`EarningsCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EarningsCalendarEvent {
    /// A report was opened.
    #[args(index)]
    Select(u32),
}

/// upcoming earnings on an agenda by day, before or after the bell on each, a chip keeping only the watchlist's.
#[component]
pub fn EarningsCalendar(props: EarningsCalendarProps, cx: Scope<EarningsCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let mine = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = move || props.reports.with(|r| (0..r.len()).filter(|i| !mine.get() || props.watched.with(|w| w.contains(&(*i as u32)))).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    toggle_chip().label(copy::EA_MINE()).pressed(Prop::bind(move || mine.get())).size(Size::Small).on_change(move |on: &bool| mine.set(*on))
                )
                .child(
                    agenda_view().label(copy::EA_TITLE()).weekdays(split(copy::EA_WEEKDAYS())).months(split(copy::EA_MONTHS())).today(copy::EA_TODAY()).empty(copy::EA_EMPTY())
                        .events(Prop::bind(move || { let at = shown(); props.reports.with(|r| at.iter().map(|i| r[*i].clone()).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { EarningsCalendarVariant::Ruled => AgendaViewVariant::Ruled, EarningsCalendarVariant::Compact => AgendaViewVariant::Compact }))
                        .on_select(move |i: &u32| if let Some(at) = shown().get(*i as usize) { cx.emit(EarningsCalendarEvent::Select(*at as u32)) })
                )
        })
    })
}
