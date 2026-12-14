//! 2021 ContentCalendar: what goes out when: a week of posts as blocks on the hour grid, or the same posts day by day, with a switch between the two. (compose 91068e5b)

use ely_nsh_base::{AgendaViewVariant, SegmentedControlVariant, Size, StackVariant, WeekViewVariant, agenda_view, segmented_control, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContentCalendar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContentCalendarProps {
    /// The first day, `2026-12-07`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each post: its day (0 to 6), from, to, title and channel.
    #[prop(default)]
    pub posts: Prop<Vec<Vec<SharedString>>>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<ContentCalendarVariant>,
}

/// The looks of [`ContentCalendar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContentCalendarVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`ContentCalendar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContentCalendarEvent {
    /// A post was opened.
    #[args(post)]
    Open(u32),
    /// The view changed: 0 grid, 1 agenda.
    #[args(view)]
    View(u32),
}

/// what goes out when: a week of posts as blocks on the hour grid, or the same posts day by day, with a switch between the two.
#[component]
pub fn ContentCalendar(props: ContentCalendarProps, cx: Scope<ContentCalendarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            let shown = dynamic(move || if view.get() == 0 {
              week_view().label(copy::CC_LABEL()).start(props.start.get()).events(props.posts.get()).weekdays(split(copy::CC_WEEKDAYS())).now(copy::CC_NOW())
                .variant(match props.variant.get() { ContentCalendarVariant::Week => WeekViewVariant::Week, ContentCalendarVariant::Day => WeekViewVariant::Day })
                .on_select(move |i: &u32| cx.emit(ContentCalendarEvent::Open(*i))).into_element()
            } else {
              agenda_view().label(copy::CC_LABEL()).weekdays(split(copy::CC_WEEKDAYS())).months(split(copy::CC_MONTHS())).today(copy::CC_TODAY()).empty(copy::CC_EMPTY()).variant(AgendaViewVariant::Compact)
                .events(props.posts.get().into_iter().map(|p| { let d: i64 = p.first().and_then(|d| d.parse().ok()).unwrap_or(0); let mut e = vec![SharedString::from(format!("2026-12-{:02}", 7 + d))]; e.extend(p.into_iter().skip(1)); e }).collect::<Vec<_>>())
                .on_select(move |i: &u32| cx.emit(ContentCalendarEvent::Open(*i))).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CC_VIEW()).items(split(copy::CC_VIEWS())).value(Prop::bind(move || view.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| { view.set(*i); cx.emit(ContentCalendarEvent::View(*i)) })
                )
                .child(
                    shown
                )
        })
    })
}
