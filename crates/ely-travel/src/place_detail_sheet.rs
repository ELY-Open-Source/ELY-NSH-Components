//! 1811 PlaceDetailSheet: a place in full: a sheet that rises with the name, keys to go, call, save or share, and tabs for the overview, reviews and details. (compose f117ead0)

use ely_nsh_base::{ButtonGroupVariant, DrawerVariant, TabsVariant, button_group, drawer, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlaceDetailSheet`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlaceDetailSheetProps {
    /// The sheet is up.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The place's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The overview, reviews and details text.
    #[prop(default)]
    pub sections: Prop<Vec<SharedString>>,
    /// From the bottom or the side.
    #[prop(default)]
    pub variant: Prop<PlaceDetailSheetVariant>,
}

/// The looks of [`PlaceDetailSheet`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlaceDetailSheetVariant {
    /// From the bottom.
    #[default]
    Bottom,
    /// From the right side.
    Side,
}

/// What a [`PlaceDetailSheet`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaceDetailSheetEvent {
    /// 0 directions, 1 call, 2 save, 3 share.
    #[args(key)]
    Action(u32),
    /// The sheet was closed.
    Close,
}

/// a place in full: a sheet that rises with the name, keys to go, call, save or share, and tabs for the overview, reviews and details.
#[component]
pub fn PlaceDetailSheet(props: PlaceDetailSheetProps, cx: Scope<PlaceDetailSheetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            drawer().open(props.open).title(props.name).close(copy::PD_CLOSE()).grabber(copy::PD_GRABBER())
                .variant(Prop::bind(move || match props.variant.get() { PlaceDetailSheetVariant::Bottom => DrawerVariant::Bottom, PlaceDetailSheetVariant::Side => DrawerVariant::Right }))
                .on_close(move || cx.emit(PlaceDetailSheetEvent::Close))
                .child(
                    button_group().label(copy::PD_ACTIONS()).items(split(copy::PD_KEYS())).variant(ButtonGroupVariant::Primary).on_press(move |i: &u32| cx.emit(PlaceDetailSheetEvent::Action(*i)))
                )
                .child(
                    tabs().label(copy::PD_TABS_LABEL()).tabs(split(copy::PD_TABS())).panels(props.sections).variant(TabsVariant::Underline)
                )
        })
    })
}
