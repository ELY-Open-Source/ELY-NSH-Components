//! 0534 SavedCardSelector: a saved card picked from a menu, the chosen card's masked number in a window with its expiry tag. (compose e926d1c2)

use ely_nsh_base::{DropdownMenuVariant, MonoReadoutVariant, Size, StackVariant, TagVariant, dropdown_menu, mono_readout, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SavedCardSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SavedCardSelectorProps {
    /// Each card's name and last four digits.
    #[prop(default)]
    pub cards: Prop<Vec<SharedString>>,
    /// Each card's expiry, `MM/YY`.
    #[prop(default)]
    pub expiries: Prop<Vec<SharedString>>,
    /// A field or quiet menu key.
    #[prop(default)]
    pub variant: Prop<SavedCardSelectorVariant>,
    /// The key's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`SavedCardSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SavedCardSelectorVariant {
    /// A field key.
    #[default]
    Field,
    /// A quiet key.
    Quiet,
}

/// What a [`SavedCardSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SavedCardSelectorEvent {
    /// Another card was chosen.
    #[args(index)]
    Change(u32),
}

/// a saved card picked from a menu, the chosen card's masked number in a window with its expiry tag.
#[component]
pub fn SavedCardSelector(props: SavedCardSelectorProps, cx: Scope<SavedCardSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            let at = move |list: Vec<SharedString>| list.get(picked.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::SC_LABEL()).trigger(Prop::bind(move || at(props.cards.get()))).items(props.cards).value(Prop::bind(move || picked.get())).checked(copy::SC_CHECKED()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { SavedCardSelectorVariant::Field => DropdownMenuVariant::Field, SavedCardSelectorVariant::Quiet => DropdownMenuVariant::Quiet }))
                        .on_change(move |i: &u32| { picked.set(*i); cx.emit(SavedCardSelectorEvent::Change(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            mono_readout().label(copy::SC_CARD()).variant(MonoReadoutVariant::Lcd).places(20).value(Prop::bind(move || at(props.cards.get())))
                        )
                        .child(
                            tag().label(Prop::bind(move || SharedString::from(copy::SC_EXPIRES().replace("{date}", &at(props.expiries.get()))))).variant(TagVariant::Outline).size(Size::Small)
                        )
                )
        })
    })
}
