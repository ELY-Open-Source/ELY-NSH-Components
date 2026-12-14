//! 1525 DeviceGrid: all devices as cards, with chips to show only some kinds. (compose 7fde77d6)

use ely_nsh_base::{CardGridVariant, ChipSelectVariant, Size, StackVariant, card_grid, chip_select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceGridProps {
    /// The device kinds to filter by.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The kinds shown.
    #[prop(default)]
    pub shown: Prop<Vec<SharedString>>,
    /// The devices.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A state line under each device.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<DeviceGridVariant>,
}

/// The looks of [`DeviceGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceGridVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`DeviceGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceGridEvent {
    /// A device was opened.
    #[args(index)]
    Open(u32),
    /// The kinds shown changed.
    #[args(kinds)]
    Filter(Vec<String>),
}

/// all devices as cards, with chips to show only some kinds.
#[component]
pub fn DeviceGrid(props: DeviceGridProps, cx: Scope<DeviceGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::DG_KINDS()).items(props.kinds).value(props.shown).size(Size::Small).variant(ChipSelectVariant::Outline)
                        .on_change(move |v: &Vec<String>| cx.emit(DeviceGridEvent::Filter(v.clone())))
                )
                .child(
                    card_grid().label(copy::DG_LABEL()).titles(props.names).meta(props.states)
                        .variant(Prop::bind(move || match props.variant.get() { DeviceGridVariant::Grid => CardGridVariant::Grid, DeviceGridVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(DeviceGridEvent::Open(*i)))
                )
        })
    })
}
