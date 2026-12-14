//! 0392 PositionCloseDialog: closes part or all of a position at market, the share set on a fader.

use ely_nsh_base::{ButtonVariant, DialogVariant, FaderVariant, Size, StackVariant, TextVariant, button, dialog, fader, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The fader's stops, in percent of the position.
const STEP: f32 = 25.0;
const FULL: f32 = 100.0;

/// The props of [`PositionCloseDialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PositionCloseDialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The instrument.
    pub symbol: Prop<SharedString>,
    /// The position's quantity.
    #[prop(default)]
    pub qty: Prop<f32>,
    /// The widest the panel gets.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`PositionCloseDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PositionCloseDialogEvent {
    /// Cancel, Escape or the backdrop asked it to close.
    Close,
    /// The close was confirmed for this quantity.
    #[args(qty)]
    Confirm(f32),
}

/// A destructive dialog: the order in words, a fader for the share in 25% stops with its readout, cancel and confirm.
#[component]
pub fn PositionCloseDialog(props: PositionCloseDialogProps, cx: Scope<PositionCloseDialogEvent>) -> impl IntoElement {
    let percent = signal(FULL);
    let closing = move || props.qty.get() * percent.get() / FULL;
    let words = text().text(Prop::bind(move || copy::CLOSE_BODY().replace("{qty}", &closing().to_string()).replace("{symbol}", &props.symbol.get()).into())).variant(TextVariant::Card);
    let readout = text().text(Prop::bind(move || copy::CLOSE_PERCENT().replace("{percent}", &percent.get().to_string()).into())).variant(TextVariant::Card);
    let share = fader()
        .label(Prop::bind(|| copy::CLOSE_SIZE()))
        .value(Prop::bind(move || percent.get()))
        .max(FULL)
        .step(STEP)
        .variant(FaderVariant::Accent)
        .on_change(move |value: &f32| percent.set(*value));
    let actions = stack().variant(StackVariant::Row)
        .size(props.size)
        .child(button().label(Prop::bind(|| copy::CLOSE_CANCEL())).variant(ButtonVariant::Quiet).on_press(move || cx.emit(PositionCloseDialogEvent::Close)))
        .child(
            button()
                .label(Prop::bind(|| copy::CLOSE_CONFIRM()))
                .variant(ButtonVariant::Primary)
                .on_press(move || cx.emit(PositionCloseDialogEvent::Confirm(closing()))),
        );
    dialog()
        .open(props.open)
        .title(Prop::bind(|| copy::CLOSE_TITLE()))
        .variant(DialogVariant::Destructive)
        .size(props.size)
        .on_close(move || cx.emit(PositionCloseDialogEvent::Close))
        .child(words)
        .child(stack().variant(StackVariant::Row).size(Size::Large).child(share).child(readout))
        .child(actions)
}
