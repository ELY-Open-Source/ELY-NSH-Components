//! 2297 ShiftLogbook: the shift logbook: the shift and who leads it, each entry along the shift, and a box to write the next entry. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, HeadingVariant, StackVariant, TextAreaVariant, TimelineVariant, button, heading, stack, text_area, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShiftLogbook`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShiftLogbookProps {
    /// The shift.
    #[prop(default)]
    pub shift: Prop<SharedString>,
    /// Who leads it.
    #[prop(default)]
    pub lead: Prop<SharedString>,
    /// Each entry.
    #[prop(default)]
    pub entries: Prop<Vec<SharedString>>,
    /// When each was written.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Who wrote each.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<ShiftLogbookVariant>,
}

/// The looks of [`ShiftLogbook`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShiftLogbookVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`ShiftLogbook`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftLogbookEvent {
    /// An entry was added.
    #[args(entry)]
    Add(String),
}

/// the shift logbook: the shift and who leads it, each entry along the shift, and a box to write the next entry.
#[component]
pub fn ShiftLogbook(props: ShiftLogbookProps, cx: Scope<ShiftLogbookEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let draft = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.shift).index(props.lead).variant(HeadingVariant::Section)
                )
                .child(
                    timeline().label(copy::SL_TITLE()).events(props.entries).times(props.times).details(props.authors).now(copy::SL_NOW()).current(Prop::bind(move || props.entries.with(|e| e.len().saturating_sub(1)) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { ShiftLogbookVariant::Rail => TimelineVariant::Rail, ShiftLogbookVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    text_area().label(copy::SL_NEXT()).placeholder(copy::SL_HINT()).value(Prop::bind(move || SharedString::from(draft.get()))).variant(TextAreaVariant::Grow).on_change(move |v: &String| draft.set(v.clone()))
                )
                .child(
                    button().label(copy::SL_ADD()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || draft.with(|d| d.trim().is_empty())))
                        .on_press(move || { cx.emit(ShiftLogbookEvent::Add(draft.get_untracked())); draft.set(String::new()) })
                )
        })
    })
}
