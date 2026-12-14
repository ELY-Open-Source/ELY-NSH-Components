//! 0726 PutawayTask: one putaway: what to move and how many from where, the target bin as bars, and a field the bin is scanned into; the right bin unlocks done. (compose ad5a89da)

use ely_nsh_base::{BarcodeVariant, ButtonVariant, CardVariant, barcode, button, card, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PutawayTask`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PutawayTaskProps {
    /// What to put away.
    #[prop(default)]
    pub sku: Prop<SharedString>,
    /// How many.
    #[prop(default)]
    pub quantity: Prop<u32>,
    /// Where it waits.
    #[prop(default)]
    pub from: Prop<SharedString>,
    /// The bin it goes to.
    #[prop(default)]
    pub bin: Prop<SharedString>,
    /// Ink or plate bars.
    #[prop(default)]
    pub variant: Prop<PutawayTaskVariant>,
}

/// The looks of [`PutawayTask`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PutawayTaskVariant {
    /// Ink bars.
    #[default]
    Ink,
    /// Bars on a plate.
    Plate,
}

/// What a [`PutawayTask`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PutawayTaskEvent {
    /// The putaway was finished.
    Done,
}

/// one putaway: what to move and how many from where, the target bin as bars, and a field the bin is scanned into; the right bin unlocks done.
#[component]
pub fn PutawayTask(props: PutawayTaskProps, cx: Scope<PutawayTaskEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let scanned = signal(String::new());
            let right = move || scanned.with(|s| s.trim().eq_ignore_ascii_case(&props.bin.get()));
            card().title(props.sku).meta(Prop::bind(move || SharedString::from(copy::PW_MOVE().replace("{n}", &props.quantity.get().to_string()).replace("{from}", &props.from.get())))).variant(CardVariant::Rail)
                .child(
                    barcode().value(props.bin).label(copy::PW_BIN())
                        .variant(Prop::bind(move || match props.variant.get() { PutawayTaskVariant::Ink => BarcodeVariant::Ink, PutawayTaskVariant::Plate => BarcodeVariant::Plate }))
                )
                .child(
                    text_field().label(copy::PW_SCAN()).placeholder(copy::PW_SCAN_HINT()).invalid(Prop::bind(move || !scanned.with(|s| s.is_empty()) && !right())).on_change(move |v: &String| scanned.set(v.clone()))
                )
                .child(
                    button().label(copy::PW_DONE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !right())).on_press(move || cx.emit(PutawayTaskEvent::Done))
                )
        })
    })
}
