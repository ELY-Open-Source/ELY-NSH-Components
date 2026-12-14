//! 1915 ServerSidebar: the rail of servers down the far edge: home on top, each server's mark with its unread lamp, the one open marked, and an add key. (compose 514165b9)

use ely_nsh_base::{IconGlyph, LedIndicatorVariant, NavigationRailVariant, Size, StackVariant, led_indicator, navigation_rail, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServerSidebar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServerSidebarProps {
    /// The servers.
    #[prop(default)]
    pub servers: Prop<Vec<SharedString>>,
    /// The indexes of servers with unread messages.
    #[prop(default)]
    pub unread: Prop<Vec<u32>>,
    /// The server open.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A rail or an expanded rail.
    #[prop(default)]
    pub variant: Prop<ServerSidebarVariant>,
}

/// The looks of [`ServerSidebar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServerSidebarVariant {
    /// A rail.
    #[default]
    Rail,
    /// An expanded rail.
    Expanded,
}

/// What a [`ServerSidebar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServerSidebarEvent {
    /// Another server was opened.
    #[args(server)]
    Change(u32),
    /// The add key was pressed.
    Add,
}

/// the rail of servers down the far edge: home on top, each server's mark with its unread lamp, the one open marked, and an add key.
#[component]
pub fn ServerSidebar(props: ServerSidebarProps, cx: Scope<ServerSidebarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let lamps = dynamic(move || stack().variant(StackVariant::Column).children(props.servers.get().into_iter().enumerate().map(move |(i, s)|
              led_indicator().label(s).lit(props.unread.with(|u| u.contains(&(i as u32)))).on(copy::SD_UNREAD()).off(copy::SD_READ()).variant(LedIndicatorVariant::Accent).size(Size::Small))).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    navigation_rail().label(copy::SD_LABEL()).items(props.servers).current(props.current).action(copy::SD_ADD()).menu(copy::SD_MENU())
                        .glyphs(Prop::bind(move || props.servers.with(|s| vec![IconGlyph::Grid; s.len()])))
                        .variant(Prop::bind(move || match props.variant.get() { ServerSidebarVariant::Rail => NavigationRailVariant::Rail, ServerSidebarVariant::Expanded => NavigationRailVariant::Expanded }))
                        .on_change(move |i: &u32| cx.emit(ServerSidebarEvent::Change(*i)))
                        .on_action(move || cx.emit(ServerSidebarEvent::Add))
                )
                .child(
                    lamps
                )
        })
    })
}
