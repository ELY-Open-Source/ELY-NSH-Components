//! 1959 Byline: who wrote a story: the author's photo, name and role, when it was published and updated, and a follow key. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, CaptionVariant, Size, StackVariant, ToggleButtonVariant, avatar, caption, label, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Byline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BylineProps {
    /// Who wrote it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// Their beat or title.
    #[prop(default)]
    pub role: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// When it was published.
    #[prop(default)]
    pub published: Prop<SharedString>,
    /// When it was last updated; empty hides the line.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// The reader follows them.
    #[prop(default)]
    pub following: Prop<bool>,
    /// An ink or accent follow key.
    #[prop(default)]
    pub variant: Prop<BylineVariant>,
}

/// The looks of [`Byline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BylineVariant {
    /// An ink key.
    #[default]
    Ink,
    /// An accent key.
    Accent,
}

/// What a [`Byline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BylineEvent {
    /// The follow changed.
    #[args(following)]
    Follow(bool),
}

/// who wrote a story: the author's photo, name and role, when it was published and updated, and a follow key.
#[component]
pub fn Byline(props: BylineProps, cx: Scope<BylineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(props.following.get_untracked());
            effect(move || on.set(props.following.get()));
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.author).src(props.src).variant(AvatarVariant::Square)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            label().text(props.author).note(props.role)
                        )
                        .child(
                            caption().text(Prop::bind(move || SharedString::from(copy::BY_PUBLISHED().replace("{time}", &props.published.get())))).variant(CaptionVariant::Note)
                        )
                        .child(
                            caption().text(Prop::bind(move || if props.updated.with(|u| u.is_empty()) { SharedString::default() } else { SharedString::from(copy::BY_UPDATED().replace("{time}", &props.updated.get())) })).variant(CaptionVariant::Note)
                        )
                )
                .child(
                    toggle_button().pressed(Prop::bind(move || on.get())).size(Size::Small)
                        .label(Prop::bind(move || SharedString::from(if on.get() { copy::BY_FOLLOWING() } else { copy::BY_FOLLOW() })))
                        .variant(Prop::bind(move || match props.variant.get() { BylineVariant::Ink => ToggleButtonVariant::Ink, BylineVariant::Accent => ToggleButtonVariant::Accent }))
                        .on_change(move |v: &bool| { on.set(*v); cx.emit(BylineEvent::Follow(*v)) })
                )
        })
    })
}
