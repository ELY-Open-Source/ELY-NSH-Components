//! 1862 PostCard: one post on a card: the author's avatar, name, handle and time, the text folded to four lines, and like, comment and share keys with their counts. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, ButtonVariant, CaptionVariant, CardVariant, IconButtonVariant, IconGlyph, Size, StackVariant, avatar, button, caption, card, icon_button, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PostCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PostCardProps {
    /// Who posted it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// Their handle.
    #[prop(default)]
    pub handle: Prop<SharedString>,
    /// Their photo; empty shows initials.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// When it was posted.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The post.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Likes, comments and shares.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// An outline, ink or rail card.
    #[prop(default)]
    pub variant: Prop<PostCardVariant>,
}

/// The looks of [`PostCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PostCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
    /// A rail card.
    Rail,
}

/// What a [`PostCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PostCardEvent {
    /// A key was pressed: 0 like, 1 comment, 2 share.
    #[args(action)]
    Act(u32),
    /// The more key was pressed.
    More,
}

/// one post on a card: the author's avatar, name, handle and time, the text folded to four lines, and like, comment and share keys with their counts.
#[component]
pub fn PostCard(props: PostCardProps, cx: Scope<PostCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let count = move |i: usize| props.counts.with(|c| c.get(i).copied().unwrap_or(0));
            let keys = dynamic(move || stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::PC_ACTIONS()).into_iter().enumerate().map(move |(i, k)|
                button().label(SharedString::from(format!("{k} {}", count(i)))).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PostCardEvent::Act(i as u32))))).into_element());
            card().title(props.author).meta(props.time)
                .variant(Prop::bind(move || match props.variant.get() { PostCardVariant::Outline => CardVariant::Outline, PostCardVariant::Ink => CardVariant::Ink, PostCardVariant::Rail => CardVariant::Rail }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    avatar().name(props.author).src(props.src).variant(AvatarVariant::Square).size(Size::Small)
                                )
                                .child(
                                    caption().text(props.handle).variant(CaptionVariant::Note)
                                )
                                .child(
                                    icon_button().glyph(IconGlyph::More).label(copy::PC_MORE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PostCardEvent::More))
                                )
                        )
                        .child(
                            truncate().text(props.text).lines(4u32).more(copy::PC_OPEN()).less(copy::PC_CLOSE())
                        )
                        .child(
                            keys
                        )
                )
        })
    })
}
