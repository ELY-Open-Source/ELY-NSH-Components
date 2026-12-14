//! 1929 ScreenShareTile: a screen being shared: the screen in a monitor bezel with a live tag, who presents it, and stop and full-screen keys. (compose 514165b9)

use ely_nsh_base::{BadgeVariant, ButtonVariant, IconButtonVariant, IconGlyph, IconVariant, Size, StackVariant, VideoFrameVariant, badge, button, icon, icon_button, stack, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScreenShareTile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScreenShareTileProps {
    /// Who is presenting.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The shared screen's stream.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// 0 you watch, 1 you present.
    #[prop(default)]
    pub role: Prop<u32>,
    /// A monitor or bare tile.
    #[prop(default)]
    pub variant: Prop<ScreenShareTileVariant>,
}

/// The looks of [`ScreenShareTile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScreenShareTileVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`ScreenShareTile`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScreenShareTileEvent {
    /// Sharing was stopped.
    Stop,
    /// The tile went full screen.
    Expand,
}

/// a screen being shared: the screen in a monitor bezel with a live tag, who presents it, and stop and full-screen keys.
#[component]
pub fn ScreenShareTile(props: ScreenShareTileProps, cx: Scope<ScreenShareTileEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let stop = dynamic(move || if props.role.get() == 1 { button().label(copy::ST_STOP()).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(ScreenShareTileEvent::Stop)).into_element() } else { badge().label(copy::ST_VIEWING()).variant(BadgeVariant::Outline).size(Size::Small).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).timecode(copy::ST_TIME()).live(copy::ST_LIVE()).paused(copy::ST_PAUSED()).play(copy::ST_PLAY()).pause(copy::ST_PAUSE())
                        .title(Prop::bind(move || SharedString::from(copy::ST_BY().replace("{name}", &props.name.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { ScreenShareTileVariant::Monitor => VideoFrameVariant::Monitor, ScreenShareTileVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::Screen).variant(IconVariant::Accent).size(Size::Small)
                        )
                        .child(
                            stop
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Expand).label(copy::ST_EXPAND()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ScreenShareTileEvent::Expand))
                        )
                )
        })
    })
}
