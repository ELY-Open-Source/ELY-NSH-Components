//! 2109 InventoryGrid: the bag as a grid of slots: each item's picture with how many there are, the slots used of the bag's room, and a sort order. (compose d6285785)

use ely_nsh_base::{DropdownMenuVariant, Size, StackVariant, ThumbnailVariant, dropdown_menu, label, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`InventoryGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct InventoryGridProps {
    /// The items.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each item's picture.
    #[prop(default)]
    pub icons: Prop<Vec<SharedString>>,
    /// How many of each.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// How many slots the bag has.
    #[prop(default)]
    pub room: Prop<u32>,
    /// Framed or film slots.
    #[prop(default)]
    pub variant: Prop<InventoryGridVariant>,
}

/// The looks of [`InventoryGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum InventoryGridVariant {
    /// Framed slots.
    #[default]
    Frame,
    /// Film slots.
    Film,
}

/// What a [`InventoryGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InventoryGridEvent {
    /// An item was picked.
    #[args(item)]
    Pick(u32),
    /// The sort order changed.
    #[args(order)]
    Sort(u32),
}

/// the bag as a grid of slots: each item's picture with how many there are, the slots used of the bag's room, and a sort order.
#[component]
pub fn InventoryGrid(props: InventoryGridProps, cx: Scope<InventoryGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(u32::MAX);
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(5).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let n32 = i as u32;
              let c = props.counts.with(|c| c.get(i).copied().unwrap_or(1));
              thumbnail().src(props.icons.with(|s| s.get(i).cloned().unwrap_or_default())).label(n).selected(picked.get() == n32).announce(copy::IG_ANNOUNCE()).size(Size::Small)
                .duration(if c > 1 { SharedString::from(copy::IG_COUNT().replace("{n}", &c.to_string())) } else { SharedString::default() })
                .variant(match props.variant.get() { InventoryGridVariant::Frame => ThumbnailVariant::Frame, InventoryGridVariant::Film => ThumbnailVariant::Film })
                .on_press(move || { picked.set(n32); cx.emit(InventoryGridEvent::Pick(n32)) }).into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            label().text(copy::IG_TITLE()).note(Prop::bind(move || SharedString::from(copy::IG_ROOM().replace("{n}", &props.names.with(|n| n.len()).to_string()).replace("{max}", &props.room.get().to_string()))))
                        )
                        .child(
                            dropdown_menu().label(copy::IG_SORT()).trigger(copy::IG_SORT()).items(split(copy::IG_ORDERS())).checked(copy::IG_CHECKED()).variant(DropdownMenuVariant::Quiet)
                                .on_change(move |i: &u32| cx.emit(InventoryGridEvent::Sort(*i)))
                        )
                )
                .child(
                    grid
                )
        })
    })
}
