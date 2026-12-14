//! 1638 TurnInstruction: the next manoeuvre as a card: its arrow, what to do, the street, and the distance to it. (compose eaaaed5c)

use ely_nsh_base::{CardVariant, IconGlyph, Size, card, icon};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TurnInstruction`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TurnInstructionProps {
    /// The manoeuvre: 0 straight on, 1 bear right, 2 turn right.
    #[prop(default)]
    pub turn: Prop<u32>,
    /// What to do.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// The street.
    #[prop(default)]
    pub street: Prop<SharedString>,
    /// The distance to it.
    #[prop(default)]
    pub distance: Prop<SharedString>,
    /// An outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<TurnInstructionVariant>,
}

/// The looks of [`TurnInstruction`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TurnInstructionVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// the next manoeuvre as a card: its arrow, what to do, the street, and the distance to it.
#[component]
pub fn TurnInstruction(props: TurnInstructionProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.action).body(props.street).meta(props.distance)
                .variant(Prop::bind(move || match props.variant.get() { TurnInstructionVariant::Outline => CardVariant::Outline, TurnInstructionVariant::Ink => CardVariant::Ink, TurnInstructionVariant::Rail => CardVariant::Rail }))
                .child(
                    icon().glyph(Prop::bind(move || match props.turn.get() { 1 => IconGlyph::ArrowUpRight, 2 => IconGlyph::ArrowRight, _ => IconGlyph::ChevronUp })).label(Some(SharedString::from(copy::TI_ARROW()))).size(Size::Large)
                )
        })
    })
}
