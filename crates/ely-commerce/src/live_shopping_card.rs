//! 0623 LiveShoppingCard: a live shopping stream: the muted video with its live mark and watcher count, the product being shown pinned under it with a buy key. (compose bb3b4726)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CardVariant, Size, StackVariant, TextVariant, VideoFrameVariant, badge, button, card, stack, text, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LiveShoppingCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LiveShoppingCardProps {
    /// The stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The show's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Watching now.
    #[prop(default)]
    pub viewers: Prop<u32>,
    /// The product on show.
    #[prop(default)]
    pub product: Prop<SharedString>,
    /// Its price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// A monitor or bare frame.
    #[prop(default)]
    pub variant: Prop<LiveShoppingCardVariant>,
}

/// The looks of [`LiveShoppingCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LiveShoppingCardVariant {
    /// A monitor frame.
    #[default]
    Monitor,
    /// A bare frame.
    Bare,
}

/// What a [`LiveShoppingCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LiveShoppingCardEvent {
    /// The product on show was bought.
    Buy,
    /// The stream was paused or played.
    #[args(paused)]
    Pause(bool),
}

/// a live shopping stream: the muted video with its live mark and watcher count, the product being shown pinned under it with a buy key.
#[component]
pub fn LiveShoppingCard(props: LiveShoppingCardProps, cx: Scope<LiveShoppingCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            card().title(props.title).variant(CardVariant::Outline)
                .child(
                    video_frame().src(props.src).title(props.title).live(copy::LS_LIVE()).paused(copy::LS_PAUSED()).play(copy::LS_PLAY()).pause(copy::LS_PAUSE())
                        .timecode(Prop::bind(move || SharedString::from(copy::LS_WATCHING().replace("{n}", &props.viewers.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { LiveShoppingCardVariant::Monitor => VideoFrameVariant::Monitor, LiveShoppingCardVariant::Bare => VideoFrameVariant::Bare }))
                        .on_pause(move |p: &bool| cx.emit(LiveShoppingCardEvent::Pause(*p)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::LS_PINNED()).variant(BadgeVariant::Live)
                        )
                        .child(
                            text().text(props.product).variant(TextVariant::Body)
                        )
                        .child(
                            text().text(props.price).variant(TextVariant::Muted)
                        )
                        .child(
                            button().label(copy::LS_BUY()).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(LiveShoppingCardEvent::Buy))
                        )
                )
        })
    })
}
