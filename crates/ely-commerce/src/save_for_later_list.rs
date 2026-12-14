//! 0641 SaveForLaterList: products set aside from the cart, each with its price, a key to move it back into the cart and one to drop it. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, IconButtonVariant, IconGlyph, PanelVariant, Size, StackVariant, TextVariant, button, icon_button, panel, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SaveForLaterList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SaveForLaterListProps {
    /// Each product.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each product's price.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// A ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<SaveForLaterListVariant>,
}

/// The looks of [`SaveForLaterList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SaveForLaterListVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`SaveForLaterList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SaveForLaterListEvent {
    /// A product was moved to the cart.
    #[args(index)]
    Move(u32),
    /// A product was dropped.
    #[args(index)]
    Remove(u32),
}

/// products set aside from the cart, each with its price, a key to move it back into the cart and one to drop it.
#[component]
pub fn SaveForLaterList(props: SaveForLaterListProps, cx: Scope<SaveForLaterListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || if props.names.with(|n| n.is_empty()) { text().text(copy::LT_EMPTY()).variant(TextVariant::Muted).into_element() } else {
                stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(|(i, name)| stack().variant(StackVariant::Row)
                    .child(text().text(name.clone()).variant(TextVariant::Body))
                    .child(text().text(props.prices.with(|p| p.get(i).cloned().unwrap_or_default())).variant(TextVariant::Muted))
                    .child(button().label(copy::LT_MOVE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(SaveForLaterListEvent::Move(i as u32))))
                    .child(icon_button().glyph(IconGlyph::Trash).label(SharedString::from(copy::LT_DROP().replace("{name}", &name))).variant(IconButtonVariant::Quiet).size(Size::Small)
                        .on_press(move || cx.emit(SaveForLaterListEvent::Remove(i as u32)))))).into_element()
            });
            panel().meta(Prop::bind(move || SharedString::from(copy::LT_COUNT().replace("{n}", &props.names.with(|n| n.len()).to_string())))).title(copy::LT_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { SaveForLaterListVariant::Ruled => PanelVariant::Ruled, SaveForLaterListVariant::Inset => PanelVariant::Inset }))
                .child(rows)
        })
    })
}
