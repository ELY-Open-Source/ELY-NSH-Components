//! 2111 ItemTooltip: an item's details on hover: its name, rarity and kind, what the lore says, and its stats as readouts. (compose d6285785)

use ely_nsh_base::{HoverCardVariant, hover_card};
use nsh_core::prelude::*;

/// The props of [`ItemTooltip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ItemTooltipProps {
    /// The item.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its kind and rarity.
    #[prop(default)]
    pub kind: Prop<SharedString>,
    /// What the lore says.
    #[prop(default)]
    pub lore: Prop<SharedString>,
    /// Its stat values.
    #[prop(default)]
    pub stats: Prop<Vec<SharedString>>,
    /// The stat names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A card or compact.
    #[prop(default)]
    pub variant: Prop<ItemTooltipVariant>,
}

/// The looks of [`ItemTooltip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ItemTooltipVariant {
    /// A card.
    #[default]
    Card,
    /// Compact.
    Compact,
}

/// What a [`ItemTooltip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ItemTooltipEvent {
    /// The item was opened.
    Open,
}

/// an item's details on hover: its name, rarity and kind, what the lore says, and its stats as readouts.
#[component]
pub fn ItemTooltip(props: ItemTooltipProps, cx: Scope<ItemTooltipEvent>) -> impl IntoElement {
    hover_card().trigger(props.name).title(props.name).subtitle(props.kind).body(props.lore).values(props.stats).labels(props.names)
        .variant(Prop::bind(move || match props.variant.get() { ItemTooltipVariant::Card => HoverCardVariant::Card, ItemTooltipVariant::Compact => HoverCardVariant::Compact }))
        .on_press(move || cx.emit(ItemTooltipEvent::Open))
}
