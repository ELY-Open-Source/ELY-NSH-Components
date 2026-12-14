//! 1529 FavoritesRow: the favorite devices as chips that switch them, under a heading with a key to edit the row. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, HeadingVariant, Size, StackVariant, button, chip_select, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FavoritesRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FavoritesRowProps {
    /// The favorite devices.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The favorites now on.
    #[prop(default)]
    pub on: Prop<Vec<SharedString>>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<FavoritesRowVariant>,
}

/// The looks of [`FavoritesRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FavoritesRowVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`FavoritesRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FavoritesRowEvent {
    /// The favorites on changed.
    #[args(names)]
    Change(Vec<String>),
    /// Edit was pressed.
    Edit,
}

/// the favorite devices as chips that switch them, under a heading with a key to edit the row.
#[component]
pub fn FavoritesRow(props: FavoritesRowProps, cx: Scope<FavoritesRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::FV_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::FV_EDIT()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(FavoritesRowEvent::Edit))
                        )
                )
                .child(
                    chip_select().label(copy::FV_LABEL()).items(props.names).value(props.on)
                        .variant(Prop::bind(move || match props.variant.get() { FavoritesRowVariant::Outline => ChipSelectVariant::Outline, FavoritesRowVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| cx.emit(FavoritesRowEvent::Change(v.clone())))
                )
        })
    })
}
