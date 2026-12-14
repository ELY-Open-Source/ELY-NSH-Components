//! 1538 HomeSwitcher: the homes on one account, each with its address, to switch between, and a key to add a home. (compose 7fde77d6)

use ely_nsh_base::{AppSwitcherVariant, ButtonVariant, Size, StackVariant, app_switcher, button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HomeSwitcher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HomeSwitcherProps {
    /// The homes.
    #[prop(default)]
    pub homes: Prop<Vec<SharedString>>,
    /// Each home's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// The home in use.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A grid or strip.
    #[prop(default)]
    pub variant: Prop<HomeSwitcherVariant>,
}

/// The looks of [`HomeSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HomeSwitcherVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`HomeSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HomeSwitcherEvent {
    /// Another home was chosen.
    #[args(index)]
    Switch(u32),
    /// Add a home was pressed.
    Add,
}

/// the homes on one account, each with its address, to switch between, and a key to add a home.
#[component]
pub fn HomeSwitcher(props: HomeSwitcherProps, cx: Scope<HomeSwitcherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    app_switcher().label(copy::HS_LABEL()).apps(props.homes).descriptions(props.addresses).current(props.current).open(copy::HS_OPEN())
                        .variant(Prop::bind(move || match props.variant.get() { HomeSwitcherVariant::Grid => AppSwitcherVariant::Grid, HomeSwitcherVariant::Strip => AppSwitcherVariant::Strip }))
                        .on_switch(move |i: &u32| cx.emit(HomeSwitcherEvent::Switch(*i)))
                )
                .child(
                    button().label(copy::HS_ADD()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(HomeSwitcherEvent::Add))
                )
        })
    })
}
