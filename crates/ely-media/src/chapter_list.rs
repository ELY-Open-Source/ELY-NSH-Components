//! 2006 ChapterList: a book's chapters down a column: the heard ones done, the one playing current, each with its length, a press jumping there. (compose 91068e5b)

use ely_nsh_base::{HeadingVariant, ProgressBarVariant, Size, StackVariant, StepsNavVariant, heading, progress_bar, stack, steps_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChapterList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChapterListProps {
    /// The chapters.
    #[prop(default)]
    pub chapters: Prop<Vec<SharedString>>,
    /// Each one's length.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// The chapter playing.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A column or row.
    #[prop(default)]
    pub variant: Prop<ChapterListVariant>,
}

/// The looks of [`ChapterList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChapterListVariant {
    /// A column.
    #[default]
    Column,
    /// A row.
    Row,
}

/// What a [`ChapterList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChapterListEvent {
    /// A chapter was chosen.
    #[args(chapter)]
    Jump(u32),
}

/// a book's chapters down a column: the heard ones done, the one playing current, each with its length, a press jumping there.
#[component]
pub fn ChapterList(props: ChapterListProps, cx: Scope<ChapterListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::CL_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::CL_PLACE().replace("{n}", &(at.get() + 1).to_string()).replace("{total}", &props.chapters.with(|c| c.len()).to_string()))))
                )
                .child(
                    steps_nav().label(copy::CL_TITLE()).steps(props.chapters).descriptions(props.lengths).current(Prop::bind(move || at.get())).step(copy::CL_STEP()).done(copy::CL_DONE())
                        .variant(Prop::bind(move || match props.variant.get() { ChapterListVariant::Column => StepsNavVariant::Column, ChapterListVariant::Row => StepsNavVariant::Row }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(ChapterListEvent::Jump(*i)) })
                )
                .child(
                    progress_bar().label(copy::CL_TITLE()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || props.chapters.with(|c| if c.is_empty() { 0.0 } else { (at.get() + 1) as f64 * 100.0 / c.len() as f64 })))
                )
        })
    })
}
