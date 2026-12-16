//! 2210 SparePartsInventory: spare parts on hand: how many are below their minimum, each part's bin, stock and minimum in a table, and a key to reorder the chosen part. (compose 247baaca)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CaptionVariant, DataTableVariant, HeadingVariant, Size, StackVariant, badge, button, caption, data_table, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SparePartsInventory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SparePartsInventoryProps {
    /// Each part: part, bin, on hand, minimum.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The parts below their minimum.
    #[prop(default)]
    pub low: Prop<Vec<u32>>,
    /// Outline or striped.
    #[prop(default)]
    pub variant: Prop<SparePartsInventoryVariant>,
}

/// The looks of [`SparePartsInventory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SparePartsInventoryVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
}

/// What a [`SparePartsInventory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SparePartsInventoryEvent {
    /// A part was reordered.
    #[args(part)]
    Reorder(u32),
}

/// spare parts on hand: how many are below their minimum, each part's bin, stock and minimum in a table, and a key to reorder the chosen part.
#[component]
pub fn SparePartsInventory(props: SparePartsInventoryProps, cx: Scope<SparePartsInventoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(u32::MAX);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::SP_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(props.low.with(|l| l.len()).to_string()))).announce(copy::SP_LOW()).size(Size::Small)
                                .variant(Prop::bind(move || if props.low.with(|l| l.is_empty()) { BadgeVariant::Outline } else { BadgeVariant::Accent }))
                        )
                )
                .child(
                    data_table().label(copy::SP_TITLE()).columns(split(copy::SP_COLUMNS())).rows(props.rows).empty(copy::SP_EMPTY()).sort(copy::SP_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SparePartsInventoryVariant::Outline => DataTableVariant::Outline, SparePartsInventoryVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(if props.low.with(|l| l.contains(&at.get())) { copy::SP_BELOW() } else { SharedString::default() })))
                )
                .child(
                    button().label(copy::SP_REORDER()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || at.get() == u32::MAX)).on_press(move || cx.emit(SparePartsInventoryEvent::Reorder(at.get_untracked())))
                )
        })
    })
}
