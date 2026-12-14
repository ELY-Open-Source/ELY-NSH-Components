//! 1991 SkipIntro: the skip key shown while the opening titles run: the key, and a bar draining as the titles near their end. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, ProgressBarVariant, Size, StackVariant, button, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SkipIntro`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SkipIntroProps {
    /// The playhead, in seconds.
    #[prop(default)]
    pub at: Prop<f64>,
    /// Where the titles start, in seconds.
    #[prop(default)]
    pub start: Prop<f64>,
    /// Where they end, in seconds.
    #[prop(default)]
    pub end: Prop<f64>,
    /// An accent or outline key.
    #[prop(default)]
    pub variant: Prop<SkipIntroVariant>,
}

/// The looks of [`SkipIntro`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SkipIntroVariant {
    /// An accent key.
    #[default]
    Accent,
    /// An outline key.
    Outline,
}

/// What a [`SkipIntro`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SkipIntroEvent {
    /// The titles were skipped to their end.
    #[args(seconds)]
    Skip(f64),
}

/// the skip key shown while the opening titles run: the key, and a bar draining as the titles near their end.
#[component]
pub fn SkipIntro(props: SkipIntroProps, cx: Scope<SkipIntroEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let skipped = signal(false);
            let key = dynamic(move || { let (a, s, e) = (props.at.get(), props.start.get(), props.end.get());
              if skipped.get() || a < s || a >= e { stack().variant(StackVariant::Row).into_element() } else {
                stack().variant(StackVariant::Column)
                  .child(button().label(copy::SI_SKIP()).size(Size::Large).variant(match props.variant.get() { SkipIntroVariant::Accent => ButtonVariant::Accent, SkipIntroVariant::Outline => ButtonVariant::Outline })
                    .on_press(move || { skipped.set(true); cx.emit(SkipIntroEvent::Skip(props.end.get_untracked())) }))
                  .child(progress_bar().label(copy::SI_LEFT()).format("").value(if e > s { (e - a) * 100.0 / (e - s) } else { 0.0 }).variant(ProgressBarVariant::Fill).size(Size::Small)).into_element() } });
            stack().variant(StackVariant::Column)
                .child(
                    key
                )
        })
    })
}
