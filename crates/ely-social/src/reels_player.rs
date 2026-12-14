//! 1874 ReelsPlayer: a short upright video: the player, a row of like, comment and share keys with counts under it, the author, the caption and the sound it uses. (compose 514165b9)

use ely_nsh_base::{AspectRatioVariant, CaptionVariant, CodeVariant, IconButtonVariant, IconGlyph, StackVariant, TextVariant, VideoPlayerVariant, aspect_ratio, caption, code, icon_button, label, stack, text, video_player};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReelsPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReelsPlayerProps {
    /// The video.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Who posted it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// The words posted with it.
    #[prop(default)]
    pub caption: Prop<SharedString>,
    /// The sound it uses.
    #[prop(default)]
    pub sound: Prop<SharedString>,
    /// Likes, comments and shares.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// Inline or theatre.
    #[prop(default)]
    pub variant: Prop<ReelsPlayerVariant>,
}

/// The looks of [`ReelsPlayer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReelsPlayerVariant {
    /// Inline.
    #[default]
    Inline,
    /// Theatre.
    Theater,
}

/// What a [`ReelsPlayer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReelsPlayerEvent {
    /// A key was pressed: 0 like, 1 comment, 2 share.
    #[args(action)]
    Act(u32),
}

/// a short upright video: the player, a row of like, comment and share keys with counts under it, the author, the caption and the sound it uses.
#[component]
pub fn ReelsPlayer(props: ReelsPlayerProps, cx: Scope<ReelsPlayerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rail = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::RP_ACTIONS()).into_iter().enumerate().map(move |(i, k)| stack().variant(StackVariant::Column)
              .child(icon_button().glyph([IconGlyph::Check, IconGlyph::Chat, IconGlyph::Upload][i.min(2)]).label(SharedString::from(k)).variant(IconButtonVariant::Floating).on_press(move || cx.emit(ReelsPlayerEvent::Act(i as u32))))
              .child(code().variant(CodeVariant::Muted).text(SharedString::from(props.counts.with(|c| c.get(i).copied().unwrap_or(0)).to_string()))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            aspect_ratio().ratio(0.5625).label(copy::RP_LABEL()).variant(AspectRatioVariant::Plain)
                                .child(
                                    video_player().src(props.src).title(props.caption)
                                        .variant(Prop::bind(move || match props.variant.get() { ReelsPlayerVariant::Inline => VideoPlayerVariant::Inline, ReelsPlayerVariant::Theater => VideoPlayerVariant::Theater }))
                                )
                        )
                        .child(
                            label().text(props.author)
                        )
                        .child(
                            text().text(props.caption).variant(TextVariant::Body)
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::RP_SOUND().replace("{sound}", &props.sound.get())))).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    rail
                )
        })
    })
}
