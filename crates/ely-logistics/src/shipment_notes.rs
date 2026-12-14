//! 0720 ShipmentNotes: notes on a shipment as a list with who wrote each and when, handling flags as chips, and a box to add a note. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, ListVariant, StackVariant, TextAreaVariant, button, chip_select, list, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShipmentNotes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShipmentNotesProps {
    /// The notes, oldest first.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Who wrote each, with when.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The handling flags on offer.
    #[prop(default)]
    pub flags: Prop<Vec<SharedString>>,
    /// Outlined or accent chips.
    #[prop(default)]
    pub variant: Prop<ShipmentNotesVariant>,
}

/// The looks of [`ShipmentNotes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShipmentNotesVariant {
    /// Outlined chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`ShipmentNotes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShipmentNotesEvent {
    /// A note was added.
    #[args(note)]
    Add(String),
    /// The flags changed.
    #[args(flags)]
    Flags(Vec<String>),
}

/// notes on a shipment as a list with who wrote each and when, handling flags as chips, and a box to add a note.
#[component]
pub fn ShipmentNotes(props: ShipmentNotesProps, cx: Scope<ShipmentNotesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let draft = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::SN_LABEL()).items(props.notes).descriptions(props.authors).empty(copy::SN_EMPTY()).variant(ListVariant::Rows)
                )
                .child(
                    chip_select().label(copy::SN_FLAGS()).items(props.flags)
                        .variant(Prop::bind(move || match props.variant.get() { ShipmentNotesVariant::Outline => ChipSelectVariant::Outline, ShipmentNotesVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(ShipmentNotesEvent::Flags(v.clone())))
                )
                .child(
                    text_area().label(copy::SN_NEW()).value(Prop::bind(move || SharedString::from(draft.get()))).placeholder(copy::SN_PLACEHOLDER()).max(500).variant(TextAreaVariant::Grow).on_change(move |v: &String| draft.set(v.clone()))
                )
                .child(
                    button().label(copy::SN_ADD()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || draft.with(|d| d.trim().is_empty())))
                        .on_press(move || { cx.emit(ShipmentNotesEvent::Add(draft.get())); draft.set(String::new()) })
                )
        })
    })
}
