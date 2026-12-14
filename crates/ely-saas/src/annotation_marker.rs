//! 1082 AnnotationMarker: notes pinned to a chart: the trace, the notes on a timeline under it at their points, and a row to pin another note to a point. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, SelectItem, Size, StackVariant, TimelineVariant, button, line_chart, select, stack, text_field, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AnnotationMarker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AnnotationMarkerProps {
    /// The series names.
    #[prop(default)]
    pub series: Prop<Vec<SharedString>>,
    /// Each series' values.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The points along the bottom.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The notes.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The point each note is pinned to.
    #[prop(default)]
    pub at: Prop<Vec<u32>>,
    /// A rail or ledger timeline.
    #[prop(default)]
    pub variant: Prop<AnnotationMarkerVariant>,
}

/// The looks of [`AnnotationMarker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AnnotationMarkerVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`AnnotationMarker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AnnotationMarkerEvent {
    /// A note was chosen.
    #[args(note)]
    Select(u32),
    /// A note was pinned.
    #[args(point, note)]
    Add(u32, String),
}

/// notes pinned to a chart: the trace, the notes on a timeline under it at their points, and a row to pin another note to a point.
#[component]
pub fn AnnotationMarker(props: AnnotationMarkerProps, cx: Scope<AnnotationMarkerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let point = signal(None::<SharedString>);
            let note = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::AM_CHART()).series(props.series).values(props.values).ticks(props.ticks)
                )
                .child(
                    timeline().label(copy::AM_NOTES()).events(props.notes).now(copy::AM_LATEST())
                        .times(Prop::bind(move || props.at.with(|a| props.ticks.with(|t| a.iter().map(|i| t.get(*i as usize).cloned().unwrap_or_default()).collect::<Vec<_>>()))))
                        .current(Prop::bind(move || props.notes.with(|n| n.len().saturating_sub(1) as u32)))
                        .variant(Prop::bind(move || match props.variant.get() { AnnotationMarkerVariant::Rail => TimelineVariant::Rail, AnnotationMarkerVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(AnnotationMarkerEvent::Select(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::AM_POINT()).items(Prop::bind(move || props.ticks.get().into_iter().enumerate().map(|(i, t)| SelectItem::new(i.to_string(), t)).collect::<Vec<_>>())).value(Prop::bind(move || point.get())).placeholder(copy::AM_PICK()).size(Size::Small)
                                .on_change(move |v: &String| point.set(Some(v.clone().into())))
                        )
                        .child(
                            text_field().label(copy::AM_NOTE()).placeholder(copy::AM_NOTE_HINT()).size(Size::Small).on_change(move |v: &String| note.set(v.clone()))
                        )
                        .child(
                            button().label(copy::AM_ADD()).variant(ButtonVariant::Primary).size(Size::Small)
                                .on_press(move || cx.emit(AnnotationMarkerEvent::Add(point.get().and_then(|p| p.parse().ok()).unwrap_or(0), note.get())))
                        )
                )
        })
    })
}
