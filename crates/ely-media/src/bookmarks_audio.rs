//! 2007 BookmarksAudio: marks saved in a recording: an add key for the current moment, then each mark's time and note with a jump on press and a remove key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CodeVariant, HeadingVariant, IconButtonVariant, IconGlyph, Size, StackVariant, button, code, heading, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BookmarksAudio`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BookmarksAudioProps {
    /// Each mark's time, in seconds.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// Each mark's note.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Muted or ink times.
    #[prop(default)]
    pub variant: Prop<BookmarksAudioVariant>,
}

/// The looks of [`BookmarksAudio`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BookmarksAudioVariant {
    /// Muted times.
    #[default]
    Muted,
    /// Ink times.
    Ink,
}

/// What a [`BookmarksAudio`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BookmarksAudioEvent {
    /// A mark was added here.
    #[args(seconds)]
    Add(f64),
    /// A mark was pressed.
    #[args(seconds)]
    Jump(f64),
    /// A mark was removed.
    #[args(mark)]
    Remove(u32),
}

/// marks saved in a recording: an add key for the current moment, then each mark's time and note with a jump on press and a remove key.
#[component]
pub fn BookmarksAudio(props: BookmarksAudioProps, cx: Scope<BookmarksAudioEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let stamp = |s: f64| SharedString::from(format!("{}:{:02}", s as u32 / 60, s as u32 % 60));
            let marks = dynamic(move || { let look = match props.variant.get() { BookmarksAudioVariant::Muted => CodeVariant::Muted, BookmarksAudioVariant::Ink => CodeVariant::Ink };
              stack().variant(StackVariant::Column).children(props.times.get().into_iter().enumerate().map(move |(i, t)|
                stack().variant(StackVariant::Row)
                  .child(code().text(stamp(t)).variant(look))
                  .child(button().label(props.notes.with(|n| n.get(i).cloned().unwrap_or_default())).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(BookmarksAudioEvent::Jump(t))))
                  .child(icon_button().glyph(IconGlyph::Trash).label(copy::BM_REMOVE()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(BookmarksAudioEvent::Remove(i as u32)))))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::BM_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().variant(ButtonVariant::Outline).size(Size::Small)
                                .label(Prop::bind(move || SharedString::from(copy::BM_ADD().replace("{time}", &stamp(props.at.get())))))
                                .on_press(move || cx.emit(BookmarksAudioEvent::Add(props.at.get_untracked())))
                        )
                )
                .child(
                    marks
                )
        })
    })
}
