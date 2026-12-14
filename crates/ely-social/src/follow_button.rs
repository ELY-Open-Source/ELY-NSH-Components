//! 1883 FollowButton: a follow key: follow, or requested for a private account; once following it asks before it unfollows. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, InlineConfirmVariant, Size, StackVariant, button, inline_confirm, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FollowButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FollowButtonProps {
    /// 0 not following, 1 following, 2 requested.
    #[prop(default)]
    pub state: Prop<u32>,
    /// The account approves followers.
    #[prop(default)]
    pub private: Prop<bool>,
    /// A primary or accent key.
    #[prop(default)]
    pub variant: Prop<FollowButtonVariant>,
    /// The key height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FollowButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FollowButtonVariant {
    /// A primary key.
    #[default]
    Primary,
    /// An accent key.
    Accent,
}

/// What a [`FollowButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FollowButtonEvent {
    /// The follow changed: 0 not following, 1 following, 2 requested.
    #[args(state)]
    Change(u32),
}

/// a follow key: follow, or requested for a private account; once following it asks before it unfollows.
#[component]
pub fn FollowButton(props: FollowButtonProps, cx: Scope<FollowButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let state = signal(props.state.get_untracked());
            effect(move || state.set(props.state.get()));
            let set = move |s: u32| { state.set(s); cx.emit(FollowButtonEvent::Change(s)) };
            let key = dynamic(move || match state.get() {
              1 => inline_confirm().action(copy::FB_FOLLOWING()).prompt(copy::FB_ASK()).confirm(copy::FB_UNFOLLOW()).cancel(copy::FB_KEEP()).done(copy::FB_DONE()).variant(InlineConfirmVariant::Plain).size(props.size.get())
                .on_confirm(move || set(0)).into_element(),
              s => button().label(SharedString::from(if s == 2 { copy::FB_REQUESTED() } else { copy::FB_FOLLOW() })).size(props.size.get())
                .variant(if s == 2 { ButtonVariant::Outline } else { match props.variant.get() { FollowButtonVariant::Primary => ButtonVariant::Primary, FollowButtonVariant::Accent => ButtonVariant::Accent } })
                .on_press(move || set(if s == 2 { 0 } else if props.private.get_untracked() { 2 } else { 1 })).into_element() });
            stack().variant(StackVariant::Row)
                .child(
                    key
                )
        })
    })
}
