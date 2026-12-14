//! 2011 QueueUpNext: the listening queue: each episode with keys to move it up or take it out, and a key to clear the queue. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CodeVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, TextVariant, button, caption, code, heading, icon_button, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QueueUpNext`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QueueUpNextProps {
    /// The queued episodes.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each one's show.
    #[prop(default)]
    pub shows: Prop<Vec<SharedString>>,
    /// Body or card text.
    #[prop(default)]
    pub variant: Prop<QueueUpNextVariant>,
}

/// The looks of [`QueueUpNext`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueueUpNextVariant {
    /// Body text.
    #[default]
    Body,
    /// Card text.
    Card,
}

/// What a [`QueueUpNext`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueueUpNextEvent {
    /// An episode was moved up.
    #[args(episode)]
    Up(u32),
    /// An episode was taken out.
    #[args(episode)]
    Remove(u32),
    /// The queue was cleared.
    Clear,
}

/// the listening queue: each episode with keys to move it up or take it out, and a key to clear the queue.
#[component]
pub fn QueueUpNext(props: QueueUpNextProps, cx: Scope<QueueUpNextEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || { let look = match props.variant.get() { QueueUpNextVariant::Body => TextVariant::Body, QueueUpNextVariant::Card => TextVariant::Card };
              stack().variant(StackVariant::Column).children(props.titles.get().into_iter().enumerate().map(move |(i, t)|
                stack().variant(StackVariant::Row)
                  .child(code().text(SharedString::from(format!("{:02}", i + 1))).variant(CodeVariant::Muted))
                  .child(stack().variant(StackVariant::Column).child(text().text(t).variant(look)).child(caption().text(props.shows.with(|s| s.get(i).cloned().unwrap_or_default())).variant(CaptionVariant::Note)))
                  .child(icon_button().glyph(IconGlyph::ChevronUp).label(copy::QU_UP()).variant(IconButtonVariant::Quiet).size(Size::Small).disabled(i == 0).on_press(move || cx.emit(QueueUpNextEvent::Up(i as u32))))
                  .child(icon_button().glyph(IconGlyph::Close).label(copy::QU_REMOVE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(QueueUpNextEvent::Remove(i as u32)))))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::QU_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::QU_CLEAR()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(QueueUpNextEvent::Clear))
                        )
                )
                .child(
                    rows
                )
        })
    })
}
