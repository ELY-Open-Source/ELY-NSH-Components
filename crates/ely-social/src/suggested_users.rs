//! 1898 SuggestedUsers: people you may know, in a row of plates: each avatar, name and why they are suggested, a follow key and a key that drops them. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, avatar, button, caption, heading, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SuggestedUsers`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuggestedUsersProps {
    /// The people suggested.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Why each is suggested.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Square or ink avatars.
    #[prop(default)]
    pub variant: Prop<SuggestedUsersVariant>,
}

/// The looks of [`SuggestedUsers`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuggestedUsersVariant {
    /// Square avatars.
    #[default]
    Square,
    /// Ink avatars.
    Ink,
}

/// What a [`SuggestedUsers`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuggestedUsersEvent {
    /// A person was followed.
    #[args(person)]
    Follow(u32),
    /// A person was dropped.
    #[args(person)]
    Dismiss(u32),
    /// The see-all key was pressed.
    All,
}

/// people you may know, in a row of plates: each avatar, name and why they are suggested, a follow key and a key that drops them.
#[component]
pub fn SuggestedUsers(props: SuggestedUsersProps, cx: Scope<SuggestedUsersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let gone = signal(Vec::<u32>::new());
            let plates = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().filter(move |(i, _)| !gone.with(|g| g.contains(&(*i as u32)))).map(move |(i, n)| { let i = i as u32;
              stack().variant(StackVariant::Column)
                .child(icon_button().glyph(IconGlyph::Close).label(SharedString::from(copy::SU_DROP().replace("{name}", &n))).variant(IconButtonVariant::Close).size(Size::Small).on_press(move || { gone.update(|g| g.push(i)); cx.emit(SuggestedUsersEvent::Dismiss(i)) }))
                .child(avatar().name(n.clone()).size(Size::Large).variant(match props.variant.get() { SuggestedUsersVariant::Square => AvatarVariant::Square, SuggestedUsersVariant::Ink => AvatarVariant::Ink }))
                .child(heading().text(n).variant(HeadingVariant::Section))
                .child(caption().text(props.reasons.with(|r| r.get(i as usize).cloned().unwrap_or_default())).variant(CaptionVariant::Note))
                .child(button().label(copy::SU_FOLLOW()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SuggestedUsersEvent::Follow(i)))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::SU_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::SU_ALL()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(SuggestedUsersEvent::All))
                        )
                )
                .child(
                    plates
                )
        })
    })
}
