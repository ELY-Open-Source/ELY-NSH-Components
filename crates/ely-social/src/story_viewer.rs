//! 1873 StoryViewer: a story over the whole screen: lamps for each frame across the top, the author and time, the frame, back and next keys, and a reply line. (compose 514165b9)

use ely_nsh_base::{ComposerVariant, FullscreenModalVariant, IconButtonVariant, IconGlyph, ImageVariant, LedBarVariant, Size, StackVariant, TextVariant, composer, fullscreen_modal, icon_button, image, led_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoryViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoryViewerProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Whose story it is.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The frames.
    #[prop(default)]
    pub images: Prop<Vec<SharedString>>,
    /// When each frame was posted.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A dim or hatched backdrop.
    #[prop(default)]
    pub variant: Prop<StoryViewerVariant>,
}

/// The looks of [`StoryViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoryViewerVariant {
    /// A card bar.
    #[default]
    Card,
    /// An ink bar.
    Ink,
}

/// What a [`StoryViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoryViewerEvent {
    /// A frame was shown.
    #[args(frame)]
    Seen(u32),
    /// A reply was sent.
    #[args(text)]
    Reply(String),
    /// The viewer closed.
    Close,
}

/// a story over the whole screen: lamps for each frame across the top, the author and time, the frame, back and next keys, and a reply line.
#[component]
pub fn StoryViewer(props: StoryViewerProps, cx: Scope<StoryViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let n = move || props.images.with(|m| m.len() as u32).max(1);
            let step = move |d: i32| { let v = (at.get_untracked() as i32 + d).clamp(0, n() as i32 - 1) as u32; at.set(v); cx.emit(StoryViewerEvent::Seen(v)) };
            fullscreen_modal().open(props.open).title(props.author).close(copy::SV_CLOSE())
                .variant(Prop::bind(move || match props.variant.get() { StoryViewerVariant::Card => FullscreenModalVariant::Card, StoryViewerVariant::Ink => FullscreenModalVariant::Ink }))
                .on_close(move || cx.emit(StoryViewerEvent::Close))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || props.times.with(|t| t.get(at.get() as usize).cloned().unwrap_or_default())))
                        )
                        .child(
                            led_bar().label(copy::SV_PROGRESS()).value(Prop::bind(move || (at.get() + 1) as f32 / n() as f32)).readout(copy::SV_READ()).segments(Prop::bind(move || n())).variant(LedBarVariant::Block).size(Size::Small)
                        )
                        .child(
                            image().alt(props.author).fallback(copy::SV_MISSING()).ratio(0.5625).variant(ImageVariant::Bleed)
                                .src(Prop::bind(move || props.images.with(|m| m.get(at.get() as usize).cloned().unwrap_or_default())))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    icon_button().glyph(IconGlyph::Previous).label(copy::SV_BACK()).variant(IconButtonVariant::Floating).on_press(move || step(-1))
                                )
                                .child(
                                    composer().label(copy::SV_REPLY()).placeholder(copy::SV_REPLY_HINT()).labels(split(copy::SV_WORDS())).variant(ComposerVariant::Bar)
                                        .on_send(move |v: &String| cx.emit(StoryViewerEvent::Reply(v.clone())))
                                )
                                .child(
                                    icon_button().glyph(IconGlyph::Next).label(copy::SV_NEXT()).variant(IconButtonVariant::Floating).on_press(move || step(1))
                                )
                        )
                )
        })
    })
}
