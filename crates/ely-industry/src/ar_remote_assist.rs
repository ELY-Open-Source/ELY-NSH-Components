//! 2222 ArRemoteAssist: remote help through augmented reality: the field camera live, tools to mark up what it shows, and the call keys. (compose 0b56c0d9)

use ely_nsh_base::{CallControlsVariant, IconGlyph, Size, StackVariant, VideoFrameVariant, call_controls, stack, toolbar, video_frame};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArRemoteAssist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArRemoteAssistProps {
    /// The field camera.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Who helps.
    #[prop(default)]
    pub expert: Prop<SharedString>,
    /// A monitor or bare.
    #[prop(default)]
    pub variant: Prop<ArRemoteAssistVariant>,
}

/// The looks of [`ArRemoteAssist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArRemoteAssistVariant {
    /// A monitor.
    #[default]
    Monitor,
    /// Bare.
    Bare,
}

/// What a [`ArRemoteAssist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArRemoteAssistEvent {
    /// A markup tool was picked.
    #[args(tool)]
    Tool(u32),
    /// The call ended.
    End,
}

/// remote help through augmented reality: the field camera live, tools to mark up what it shows, and the call keys.
#[component]
pub fn ArRemoteAssist(props: ArRemoteAssistProps, cx: Scope<ArRemoteAssistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    video_frame().src(props.src).title(Prop::bind(move || SharedString::from(copy::AA_WITH().replace("{name}", &props.expert.get())))).live(copy::AA_LIVE()).paused(copy::AA_PAUSED()).play(copy::AA_PLAY()).pause(copy::AA_PAUSE())
                        .variant(Prop::bind(move || match props.variant.get() { ArRemoteAssistVariant::Monitor => VideoFrameVariant::Monitor, ArRemoteAssistVariant::Bare => VideoFrameVariant::Bare }))
                )
                .child(
                    toolbar().label(copy::AA_TOOLS()).tools(split(copy::AA_TOOL_NAMES())).glyphs(vec![IconGlyph::Pen, IconGlyph::Rect, IconGlyph::Eraser]).more(copy::AA_MORE()).size(Size::Small)
                        .on_use(move |i: &u32| cx.emit(ArRemoteAssistEvent::Tool(*i)))
                )
                .child(
                    call_controls().label(copy::AA_CALL()).labels(split(copy::AA_CALL_WORDS())).variant(CallControlsVariant::Dock).on_end(move || cx.emit(ArRemoteAssistEvent::End))
                )
        })
    })
}
