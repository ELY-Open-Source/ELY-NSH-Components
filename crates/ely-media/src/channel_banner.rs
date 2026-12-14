//! 1978 ChannelBanner: a channel's top: the wide banner, the avatar, the name with handle and subscribers, the subscribe key, and the channel's tabs. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, HeadingVariant, ImageVariant, SegmentedNavVariant, Size, StackVariant, avatar, button, caption, heading, image, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChannelBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChannelBannerProps {
    /// The banner picture.
    #[prop(default)]
    pub banner: Prop<SharedString>,
    /// The channel.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its handle.
    #[prop(default)]
    pub handle: Prop<SharedString>,
    /// How many subscribe.
    #[prop(default)]
    pub subscribers: Prop<SharedString>,
    /// A bleeding or framed banner.
    #[prop(default)]
    pub variant: Prop<ChannelBannerVariant>,
}

/// The looks of [`ChannelBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChannelBannerVariant {
    /// Bleeds.
    #[default]
    Bleed,
    /// A frame.
    Frame,
}

/// What a [`ChannelBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChannelBannerEvent {
    /// The subscribe key was pressed.
    Subscribe,
    /// A tab was chosen.
    #[args(tab)]
    Tab(u32),
}

/// a channel's top: the wide banner, the avatar, the name with handle and subscribers, the subscribe key, and the channel's tabs.
#[component]
pub fn ChannelBanner(props: ChannelBannerProps, cx: Scope<ChannelBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tab = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.banner).alt(props.name).fallback(copy::CB_MISSING()).ratio(4.0)
                        .variant(Prop::bind(move || match props.variant.get() { ChannelBannerVariant::Bleed => ImageVariant::Bleed, ChannelBannerVariant::Frame => ImageVariant::Frame }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).variant(AvatarVariant::Ink).size(Size::Large)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    heading().text(props.name).variant(HeadingVariant::Title)
                                )
                                .child(
                                    caption().text(Prop::bind(move || SharedString::from(copy::CB_LINE().replace("{handle}", &props.handle.get()).replace("{n}", &props.subscribers.get())))).variant(CaptionVariant::Note)
                                )
                        )
                        .child(
                            button().label(copy::CB_SUBSCRIBE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ChannelBannerEvent::Subscribe))
                        )
                )
                .child(
                    segmented_nav().label(copy::CB_TABS()).items(split(copy::CB_TAB_NAMES())).current(Prop::bind(move || tab.get())).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| { tab.set(*i); cx.emit(ChannelBannerEvent::Tab(*i)) })
                )
        })
    })
}
