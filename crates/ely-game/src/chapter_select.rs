//! 2103 ChapterSelect: the chapters to replay as shots in a grid, the locked ones held back, the collectibles found in each, and how far the story is. (compose d6285785)

use ely_nsh_base::{CaptionVariant, ProgressBarVariant, Size, StackVariant, ThumbnailVariant, caption, progress_bar, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChapterSelect`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChapterSelectProps {
    /// The chapters.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each chapter's shot.
    #[prop(default)]
    pub shots: Prop<Vec<SharedString>>,
    /// The collectibles found in each.
    #[prop(default)]
    pub found: Prop<Vec<SharedString>>,
    /// How many are open.
    #[prop(default)]
    pub unlocked: Prop<u32>,
    /// Framed or film shots.
    #[prop(default)]
    pub variant: Prop<ChapterSelectVariant>,
}

/// The looks of [`ChapterSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChapterSelectVariant {
    /// Framed shots.
    #[default]
    Frame,
    /// Film shots.
    Film,
}

/// What a [`ChapterSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChapterSelectEvent {
    /// An open chapter was picked.
    #[args(chapter)]
    Pick(u32),
}

/// the chapters to replay as shots in a grid, the locked ones held back, the collectibles found in each, and how far the story is.
#[component]
pub fn ChapterSelect(props: ChapterSelectProps, cx: Scope<ChapterSelectEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(3).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let n32 = i as u32;
              let open = n32 < props.unlocked.get();
              stack().variant(StackVariant::Column)
                .child(thumbnail().src(if open { props.shots.with(|s| s.get(i).cloned().unwrap_or_default()) } else { SharedString::default() }).label(if open { n } else { SharedString::from(copy::CT_LOCKED()) })
                  .duration(SharedString::from(copy::CT_NUMBER().replace("{n}", &(i + 1).to_string()))).announce(copy::CT_ANNOUNCE()).size(Size::Small)
                  .variant(match props.variant.get() { ChapterSelectVariant::Frame => ThumbnailVariant::Frame, ChapterSelectVariant::Film => ThumbnailVariant::Film })
                  .on_press(move || if open { cx.emit(ChapterSelectEvent::Pick(n32)) }))
                .child(caption().text(props.found.with(|f| f.get(i).cloned().unwrap_or_default())).variant(CaptionVariant::Note))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::CT_STORY()).format(copy::CT_PERCENT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || props.names.with(|n| if n.is_empty() { 0.0 } else { props.unlocked.get() as f64 * 100.0 / n.len() as f64 })))
                )
                .child(
                    grid
                )
        })
    })
}
