//! 1887 HighlightsRow: saved story highlights along a profile: each cover with its name, a vermilion reticle on the one chosen, and a new key at the end. (compose 514165b9)

use ely_nsh_base::{IconButtonVariant, IconGlyph, Size, StackVariant, ThumbnailVariant, icon_button, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HighlightsRow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HighlightsRowProps {
    /// Each highlight's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each highlight's cover.
    #[prop(default)]
    pub covers: Prop<Vec<SharedString>>,
    /// Framed or film covers.
    #[prop(default)]
    pub variant: Prop<HighlightsRowVariant>,
}

/// The looks of [`HighlightsRow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HighlightsRowVariant {
    /// Framed covers.
    #[default]
    Frame,
    /// Film covers.
    Film,
}

/// What a [`HighlightsRow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HighlightsRowEvent {
    /// A highlight was opened.
    #[args(highlight)]
    Open(u32),
    /// The new key was pressed.
    Add,
}

/// saved story highlights along a profile: each cover with its name, a vermilion reticle on the one chosen, and a new key at the end.
#[component]
pub fn HighlightsRow(props: HighlightsRowProps, cx: Scope<HighlightsRowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(u32::MAX);
            let covers = dynamic(move || stack().variant(StackVariant::Row).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let i = i as u32;
              thumbnail().src(props.covers.with(|c| c.get(i as usize).cloned().unwrap_or_default())).label(n.clone()).selected(chosen.get() == i).announce(SharedString::from(copy::HR_OPEN().replace("{name}", &n))).size(Size::Small)
                .variant(match props.variant.get() { HighlightsRowVariant::Frame => ThumbnailVariant::Frame, HighlightsRowVariant::Film => ThumbnailVariant::Film })
                .on_press(move || { chosen.set(i); cx.emit(HighlightsRowEvent::Open(i)) }) })).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    covers
                )
                .child(
                    icon_button().glyph(IconGlyph::Plus).label(copy::HR_NEW()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(HighlightsRowEvent::Add))
                )
        })
    })
}
