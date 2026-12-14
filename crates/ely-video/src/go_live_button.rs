//! 1482 GoLiveButton: the key to go live, held to the end so it is not hit by chance; while live it turns into a held key to end the stream, with the live tag. (compose dd463052)

use ely_nsh_base::{BadgeVariant, HoldButtonVariant, Size, StackVariant, badge, hold_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GoLiveButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GoLiveButtonProps {
    /// The stream is live.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Accent or ink live tag.
    #[prop(default)]
    pub variant: Prop<GoLiveButtonVariant>,
}

/// The looks of [`GoLiveButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GoLiveButtonVariant {
    /// An accent tag.
    #[default]
    Accent,
    /// An ink tag.
    Ink,
}

/// What a [`GoLiveButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GoLiveButtonEvent {
    /// The stream was started or ended.
    #[args(on)]
    Live(bool),
}

/// the key to go live, held to the end so it is not hit by chance; while live it turns into a held key to end the stream, with the live tag.
#[component]
pub fn GoLiveButton(props: GoLiveButtonProps, cx: Scope<GoLiveButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let live = signal(props.live.get_untracked());
            effect(move || live.set(props.live.get()));
            let key = dynamic(move || if live.get() {
              hold_button().label(copy::GL_END()).variant(HoldButtonVariant::Erase).on_confirm(move || { live.set(false); cx.emit(GoLiveButtonEvent::Live(false)) }).into_element()
            } else {
              hold_button().label(copy::GL_START()).variant(HoldButtonVariant::Confirm).on_confirm(move || { live.set(true); cx.emit(GoLiveButtonEvent::Live(true)) }).into_element()
            });
            stack().variant(StackVariant::Row)
                .child(
                    key
                )
                .child(
                    badge().label(Prop::bind(move || SharedString::from(if live.get() { copy::GL_LIVE() } else { copy::GL_OFF() }))).announce(copy::GL_ANNOUNCE()).size(Size::Small)
                        .variant(Prop::bind(move || if !live.get() { BadgeVariant::Outline } else { match props.variant.get() { GoLiveButtonVariant::Accent => BadgeVariant::Live, GoLiveButtonVariant::Ink => BadgeVariant::Ink } }))
                )
        })
    })
}
