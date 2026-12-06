//! Timeline: events in time order on a 1pt rail; each event an LED, the latest lit in the accent.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    stack::space,
    tokens::{LINE, SPACE_SMALL, Size},
    typography::{body, label, value},
};

/// One event of a [`Timeline`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TimelineEntry {
    /// When, as the app formats it; monospace.
    pub time: SharedString,
    /// What happened.
    pub title: SharedString,
}

/// The look of a [`Timeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TimelineVariant {
    /// Top to bottom: time, LED, event.
    #[default]
    Default,
    /// Left to right on a desktop; phones keep top to bottom.
    Horizontal,
}

/// The props of [`Timeline`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TimelineProps {
    /// The name above it, uppercased; also what screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The events, oldest first.
    #[prop(default)]
    pub entries: Prop<Vec<TimelineEntry>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TimelineVariant>,
    /// The space between events: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a screen reader says for one event.
fn spoken(entry: &TimelineEntry) -> SharedString {
    format!("{}, {}", entry.time, entry.title).into()
}

/// An 8pt LED: hollow in the dim foreground, or lit in the accent.
fn led(lit: impl Fn() -> bool + Copy + 'static) -> View {
    view()
        .size(px(8.0))
        .flex_shrink(0.0)
        .rounded_full()
        .border(LINE)
        .border_color(move || {
            if lit() {
                theme().primary
            } else {
                theme().muted_foreground
            }
        })
        .bg(move || {
            if lit() {
                theme().primary
            } else {
                theme().background
            }
        })
}

/// A read-only list; the look is fixed when it is built.
#[component]
pub fn Timeline(props: TimelineProps) -> impl IntoElement {
    let across = is_desktop() && props.variant.get_untracked() == TimelineVariant::Horizontal;
    let count = move || props.entries.with(|e| e.len());
    let gap = move || space(props.size.get());
    let entry = move |item: ReadSignal<TimelineEntry>, at: ReadSignal<usize>| {
        let last = move || at.get() + 1 == count();
        let rail = move || view().bg(move || theme().border);
        let time = value(move || item.get().time).text_color(move || theme().muted_foreground);
        let title = body(move || item.get().title).text_color(move || theme().foreground);
        let event = view()
            .role(AccessibilityRole::Text)
            .label(move || spoken(&item.get()));
        if across {
            event
                .flex_1()
                .flex_col()
                .gap(px(8.0))
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .child(led(last))
                        .child(when(move || !last(), move || rail().h(LINE).flex_1())),
                )
                .child(time)
                .child(title.pr(gap))
        } else {
            event
                .flex_row()
                .items_stretch()
                .gap(SPACE_SMALL)
                .child(time.w(px(56.0)).flex_shrink(0.0))
                .child(
                    view()
                        .flex_col()
                        .items_center()
                        .w(px(8.0))
                        .child(led(last).mt(px(6.0)))
                        .child(when(move || !last(), move || rail().w(LINE).flex_1())),
                )
                .child(title.flex_1().pb(gap))
        }
    };
    let events = view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(each(move || props.entries.get(), spoken, entry));
    let events = if across {
        events.flex_row()
    } else {
        events.flex_col()
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(label(props.label))
        .child(events)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_reads_as_its_time_then_what_happened() {
        let e = TimelineEntry {
            time: "21:04".into(),
            title: "Bounce".into(),
        };
        assert_eq!(spoken(&e), "21:04, Bounce");
    }
}
