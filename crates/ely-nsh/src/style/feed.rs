//! Feed: posts newest first; only the posts in view exist, and nearing the end asks the app for more.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    avatar::avatar,
    button::{ButtonVariant, button},
    spinner::spinner,
    stack::space,
    tokens::{LINE, SPACE_SMALL, Size},
    typography::{body, label, title, value},
};
use crate::copy;

/// One post of a [`Feed`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct FeedPost {
    /// Who wrote it; its initials fill the avatar.
    pub author: SharedString,
    /// When, as the app formats it; monospace.
    pub time: SharedString,
    /// What it says.
    pub body: SharedString,
}

/// The look of a [`Feed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeedVariant {
    /// An avatar beside each post, a 1px rule between posts.
    #[default]
    Default,
    /// No avatars or rules: author and time over the text.
    Compact,
}

/// The props of [`Feed`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FeedProps {
    /// The name above it, uppercased; also what screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The posts loaded so far, in order.
    #[prop(default)]
    pub posts: Prop<Vec<FeedPost>>,
    /// How many posts there are in all; 0 while unknown, so more is always offered.
    #[prop(default)]
    pub total: Prop<u32>,
    /// The app is loading more: the end shows a spinner instead of the button.
    #[prop(default)]
    pub busy: Prop<bool>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<FeedVariant>,
    /// The space around each post: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Feed`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedEvent {
    /// The user neared the end or pressed the button: load the posts after the held ones.
    LoadMore,
    /// A post was pressed (a tap, a click, or Return on it), by index.
    Press(u32),
}

/// Whether there are posts past the `held` ones.
pub fn more(held: usize, total: u32) -> bool {
    total == 0 || held < total as usize
}

/// What a screen reader says for one post.
fn spoken(post: &FeedPost) -> SharedString {
    format!("{}, {}, {}", post.author, post.time, post.body).into()
}

/// Recycled posts of NSH's virtual list in a bounded scroll, with the load button or a spinner at its end.
#[component]
pub fn Feed(props: FeedProps, cx: Scope<FeedEvent>) -> impl IntoElement {
    let compact = props.variant.get_untracked() == FeedVariant::Compact;
    let pad = move || space(props.size.get());
    let count = move || props.posts.with(|p| p.len());
    let ask = move || {
        if !props.busy.get_untracked() && more(count(), props.total.get_untracked()) {
            cx.emit(FeedEvent::LoadMore);
        }
    };
    let row = move |at: Position| {
        let post = move || {
            props
                .posts
                .with(|p| p.get(at.index()).cloned().unwrap_or_default())
        };
        let head = view()
            .flex_row()
            .items_baseline()
            .gap(SPACE_SMALL)
            .child(title(move || post().author))
            .child(value(move || post().time).text_color(move || theme().muted_foreground));
        let words = view()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(4.0))
            .child(head)
            .child(body(move || post().body));
        let face = view()
            .flex_row()
            .items_start()
            .gap(SPACE_SMALL)
            .py(pad)
            .px(px(if is_desktop() { 24.0 } else { 16.0 }))
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || spoken(&post()))
            .on_press(move || cx.emit(FeedEvent::Press(at.index() as u32)))
            .hover(|s| s.bg(move || theme().muted))
            .focus(super::tokens::focus_ring);
        if compact {
            face.child(words)
        } else {
            face.border_b(LINE)
                .border_color(move || theme().border)
                .child(avatar().name(move || post().author).size(Size::Small))
                .child(words)
        }
    };
    let end = view()
        .flex_row()
        .justify_center()
        .py(SPACE_SMALL)
        .child(when(
            move || props.busy.get(),
            || spinner().label(SharedString::from(copy::FEED_LOADING)),
        ))
        .child(when(
            move || !props.busy.get() && more(count(), props.total.get()),
            move || {
                button()
                    .label(SharedString::from(copy::FEED_LOAD_MORE))
                    .variant(ButtonVariant::Ghost)
                    .on_press(move |_: &()| ask())
            },
        ));
    let posts = virtual_list(count, row)
        .flex_1()
        .min_h(px(0.0))
        .estimated_item_size(px(96.0))
        .footer(end)
        .on_load_more(ask);
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(posts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_is_offered_until_every_post_is_held() {
        assert!(more(10, 0));
        assert!(more(10, 11));
        assert!(!more(11, 11));
    }
}
