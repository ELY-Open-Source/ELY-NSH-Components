//! 1998 PlaybackChapters: the chapter playing: its art large, its name and number, marks for every chapter, and keys to the chapter before and after. (compose 91068e5b)

use ely_nsh_base::{HeadingVariant, IconButtonVariant, IconGlyph, ImageVariant, PageDotsVariant, Size, StackVariant, heading, icon_button, image, page_dots, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PlaybackChapters`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PlaybackChaptersProps {
    /// Each chapter's art.
    #[prop(default)]
    pub arts: Prop<Vec<SharedString>>,
    /// Each chapter's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The chapter playing.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Dots or bars.
    #[prop(default)]
    pub variant: Prop<PlaybackChaptersVariant>,
}

/// The looks of [`PlaybackChapters`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PlaybackChaptersVariant {
    /// Dots.
    #[default]
    Dots,
    /// Bars.
    Bars,
}

/// What a [`PlaybackChapters`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PlaybackChaptersEvent {
    /// A chapter was chosen.
    #[args(chapter)]
    Jump(u32),
}

/// the chapter playing: its art large, its name and number, marks for every chapter, and keys to the chapter before and after.
#[component]
pub fn PlaybackChapters(props: PlaybackChaptersProps, cx: Scope<PlaybackChaptersEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            let n = move || props.names.with(|v| v.len() as u32).max(1);
            let go = move |i: u32| { let v = i.min(n() - 1); at.set(v); cx.emit(PlaybackChaptersEvent::Jump(v)) };
            stack().variant(StackVariant::Column)
                .child(
                    image().alt(copy::PH_ART()).fallback(copy::PH_MISSING()).ratio(1.0).variant(ImageVariant::Frame)
                        .src(Prop::bind(move || props.arts.with(|a| a.get(at.get() as usize).cloned().unwrap_or_default())))
                )
                .child(
                    heading().variant(HeadingVariant::Section)
                        .text(Prop::bind(move || props.names.with(|v| v.get(at.get() as usize).cloned().unwrap_or_default())))
                        .index(Prop::bind(move || SharedString::from(format!("{:02}", at.get() + 1))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon_button().glyph(IconGlyph::Previous).label(copy::PH_BACK()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || go(at.get_untracked().saturating_sub(1)))
                        )
                        .child(
                            page_dots().total(Prop::bind(n)).value(Prop::bind(move || at.get())).label(copy::PH_LABEL()).item_label(copy::PH_ITEM())
                                .variant(Prop::bind(move || match props.variant.get() { PlaybackChaptersVariant::Dots => PageDotsVariant::Dots, PlaybackChaptersVariant::Bars => PageDotsVariant::Bars }))
                                .on_change(move |i: &u32| go(*i))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Next).label(copy::PH_NEXT()).variant(IconButtonVariant::Outline).size(Size::Small).on_press(move || go(at.get_untracked() + 1))
                        )
                )
        })
    })
}
