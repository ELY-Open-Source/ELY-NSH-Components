//! 1903 ChannelList: a server's channels in folding categories down the side, the open one marked, the unread count at the foot and a key to make a channel. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, SideBarVariant, Size, StackVariant, button, side_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChannelList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChannelListProps {
    /// The category names.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The channels.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each channel's category, an index in `categories`.
    #[prop(default)]
    pub members: Prop<Vec<u32>>,
    /// The channel open.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Unread messages across the channels.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// A panel or ink side.
    #[prop(default)]
    pub variant: Prop<ChannelListVariant>,
}

/// The looks of [`ChannelList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChannelListVariant {
    /// A panel.
    #[default]
    Panel,
    /// Ink.
    Ink,
}

/// What a [`ChannelList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChannelListEvent {
    /// A channel was opened.
    #[args(channel)]
    Open(u32),
    /// The new-channel key was pressed.
    Create,
}

/// a server's channels in folding categories down the side, the open one marked, the unread count at the foot and a key to make a channel.
#[component]
pub fn ChannelList(props: ChannelListProps, cx: Scope<ChannelListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    side_bar().label(copy::CN_LABEL()).sections(props.categories).members(props.members).current(props.current).toggle(split(copy::CN_FOLD()))
                        .items(Prop::bind(move || props.channels.with(|c| c.iter().map(|c| SharedString::from(format!("# {c}"))).collect::<Vec<_>>())))
                        .footer(Prop::bind(move || SharedString::from(copy::CN_UNREAD().replace("{n}", &props.unread.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { ChannelListVariant::Panel => SideBarVariant::Panel, ChannelListVariant::Ink => SideBarVariant::Ink }))
                        .on_navigate(move |i: &u32| cx.emit(ChannelListEvent::Open(*i)))
                )
                .child(
                    button().label(copy::CN_NEW()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ChannelListEvent::Create))
                )
        })
    })
}
