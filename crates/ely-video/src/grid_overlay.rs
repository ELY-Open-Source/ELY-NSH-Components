//! 1453 GridOverlay: guides over the frame: the grid to draw, and chips for a center cross and a horizon line. (compose dd463052)

use ely_nsh_base::{DropdownMenuVariant, Size, StackVariant, ToggleChipVariant, dropdown_menu, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GridOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GridOverlayProps {
    /// The grids to choose.
    #[prop(default)]
    pub grids: Prop<Vec<SharedString>>,
    /// The grid drawn.
    #[prop(default)]
    pub grid: Prop<u32>,
    /// Field or quiet menu.
    #[prop(default)]
    pub variant: Prop<GridOverlayVariant>,
}

/// The looks of [`GridOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GridOverlayVariant {
    /// A field menu.
    #[default]
    Field,
    /// A quiet menu.
    Quiet,
}

/// What a [`GridOverlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GridOverlayEvent {
    /// Another grid was chosen.
    #[args(grid)]
    Grid(u32),
    /// The center cross was switched.
    #[args(on)]
    Cross(bool),
    /// The horizon line was switched.
    #[args(on)]
    Horizon(bool),
}

/// guides over the frame: the grid to draw, and chips for a center cross and a horizon line.
#[component]
pub fn GridOverlay(props: GridOverlayProps, cx: Scope<GridOverlayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    dropdown_menu().label(copy::GO_GRID()).trigger(copy::GO_PICK()).checked(copy::GO_CHECKED()).items(props.grids).value(props.grid).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { GridOverlayVariant::Field => DropdownMenuVariant::Field, GridOverlayVariant::Quiet => DropdownMenuVariant::Quiet }))
                        .on_change(move |i: &u32| cx.emit(GridOverlayEvent::Grid(*i)))
                )
                .child(
                    toggle_chip().label(copy::GO_CROSS()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(GridOverlayEvent::Cross(*v)))
                )
                .child(
                    toggle_chip().label(copy::GO_HORIZON()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(GridOverlayEvent::Horizon(*v)))
                )
        })
    })
}
