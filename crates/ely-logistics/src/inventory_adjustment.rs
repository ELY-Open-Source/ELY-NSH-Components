//! 0749 InventoryAdjustment: correcting stock by hand: units added or taken off, the reason picked, a note, and the new on-hand shown before it is posted. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, NumberFieldVariant, NumberRange, PanelVariant, RadioGroupVariant, TextAreaVariant, button, number_display, number_field, panel, radio_group, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InventoryAdjustment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InventoryAdjustmentProps {
    /// The SKU adjusted.
    #[prop(default)]
    pub sku: Prop<SharedString>,
    /// Units on hand now.
    #[prop(default)]
    pub stock: Prop<f64>,
    /// Reason rows or cards.
    #[prop(default)]
    pub variant: Prop<InventoryAdjustmentVariant>,
}

/// The looks of [`InventoryAdjustment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InventoryAdjustmentVariant {
    /// Reason rows.
    #[default]
    List,
    /// Reason cards.
    Card,
}

/// What a [`InventoryAdjustment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InventoryAdjustmentEvent {
    /// The adjustment was posted.
    #[args(change, reason, note)]
    Adjust(f64, u32, String),
}

/// correcting stock by hand: units added or taken off, the reason picked, a note, and the new on-hand shown before it is posted.
#[component]
pub fn InventoryAdjustment(props: InventoryAdjustmentProps, cx: Scope<InventoryAdjustmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let change = signal(0.0f64);
            let reason = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.sku).meta(Prop::bind(move || SharedString::from(copy::IA_NOW().replace("{n}", &format!("{:.0}", props.stock.get()))))).variant(PanelVariant::Ruled)
                .child(
                    number_field().label(copy::IA_CHANGE()).hint(copy::IA_CHANGE_HINT()).value(Prop::bind(move || change.get())).range(NumberRange::new(-99999.0, 99999.0, 1.0)).variant(NumberFieldVariant::Stepper)
                        .on_change(move |x: &f64| change.set(*x))
                )
                .child(
                    number_display().label(copy::IA_AFTER()).value(Prop::bind(move || props.stock.get() + change.get())).decimals(0).unit(copy::IA_UNIT())
                )
                .child(
                    radio_group().label(copy::IA_REASON()).items(split(copy::IA_REASONS())).value(Prop::bind(move || reason.get())).on_change(move |i: &u32| reason.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { InventoryAdjustmentVariant::List => RadioGroupVariant::List, InventoryAdjustmentVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    text_area().label(copy::IA_NOTE()).placeholder(copy::IA_NOTE_HINT()).max(300).variant(TextAreaVariant::Fixed).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button().label(copy::IA_POST()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || change.get() == 0.0))
                        .on_press(move || cx.emit(InventoryAdjustmentEvent::Adjust(change.get(), reason.get(), note.get())))
                )
        })
    })
}
