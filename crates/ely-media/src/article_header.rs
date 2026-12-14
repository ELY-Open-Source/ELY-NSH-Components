//! 1957 ArticleHeader: the top of a story: the section tag, the headline over a heavy rule, the standfirst, and the author with the time it was published. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, ButtonVariant, HeadingVariant, Size, StackVariant, TextVariant, avatar, button, heading, label, stack, text};
use nsh_core::prelude::*;

/// The props of [`ArticleHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArticleHeaderProps {
    /// The section it runs in.
    #[prop(default)]
    pub section: Prop<SharedString>,
    /// The headline.
    #[prop(default)]
    pub headline: Prop<SharedString>,
    /// The line under the headline.
    #[prop(default)]
    pub standfirst: Prop<SharedString>,
    /// Who wrote it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// When it was published.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// A title or display headline.
    #[prop(default)]
    pub variant: Prop<ArticleHeaderVariant>,
}

/// The looks of [`ArticleHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArticleHeaderVariant {
    /// A title headline.
    #[default]
    Title,
    /// A display headline.
    Display,
}

/// What a [`ArticleHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArticleHeaderEvent {
    /// The section tag was pressed.
    Section,
}

/// the top of a story: the section tag, the headline over a heavy rule, the standfirst, and the author with the time it was published.
#[component]
pub fn ArticleHeader(props: ArticleHeaderProps, cx: Scope<ArticleHeaderEvent>) -> impl IntoElement {
    stack().variant(StackVariant::Column)
        .child(
            button().label(props.section).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(ArticleHeaderEvent::Section))
        )
        .child(
            heading().text(props.headline)
                .variant(Prop::bind(move || match props.variant.get() { ArticleHeaderVariant::Title => HeadingVariant::Title, ArticleHeaderVariant::Display => HeadingVariant::Display }))
        )
        .child(
            text().text(props.standfirst).variant(TextVariant::Muted)
        )
        .child(
            stack().variant(StackVariant::Row)
                .child(
                    avatar().name(props.author).variant(AvatarVariant::Round).size(Size::Small)
                )
                .child(
                    label().text(props.author).note(props.time)
                )
        )
}
