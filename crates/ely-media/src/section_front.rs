//! 1967 SectionFront: a section's front page: its large title with a search, tabs for its desks, and the stories of the chosen desk. (compose 91068e5b)

use ely_nsh_base::{LargeTitleHeaderVariant, ListVariant, SegmentedNavVariant, Size, large_title_header, list, segmented_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SectionFront`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SectionFrontProps {
    /// The section.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its desks.
    #[prop(default)]
    pub desks: Prop<Vec<SharedString>>,
    /// The stories of the chosen desk.
    #[prop(default)]
    pub headlines: Prop<Vec<SharedString>>,
    /// Each story's time and author.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// A plain or ink title.
    #[prop(default)]
    pub variant: Prop<SectionFrontVariant>,
}

/// The looks of [`SectionFront`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SectionFrontVariant {
    /// A plain title.
    #[default]
    Plain,
    /// An ink title.
    Ink,
}

/// What a [`SectionFront`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SectionFrontEvent {
    /// A desk was chosen.
    #[args(desk)]
    Desk(u32),
    /// A story was opened.
    #[args(story)]
    Open(u32),
    /// A search was made.
    #[args(query)]
    Search(String),
}

/// a section's front page: its large title with a search, tabs for its desks, and the stories of the chosen desk.
#[component]
pub fn SectionFront(props: SectionFrontProps, cx: Scope<SectionFrontEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let desk = signal(0u32);
            large_title_header().title(props.title).subtitle(copy::SF_SUBTITLE()).placeholder(copy::SF_SEARCH()).labels(split(copy::SF_KEYS()))
                .variant(Prop::bind(move || match props.variant.get() { SectionFrontVariant::Plain => LargeTitleHeaderVariant::Plain, SectionFrontVariant::Ink => LargeTitleHeaderVariant::Ink }))
                .on_search(move |q: &SharedString| cx.emit(SectionFrontEvent::Search(q.to_string())))
                .child(
                    segmented_nav().label(copy::SF_DESKS()).items(props.desks).current(Prop::bind(move || desk.get())).variant(SegmentedNavVariant::Strip).size(Size::Small)
                        .on_change(move |i: &u32| { desk.set(*i); cx.emit(SectionFrontEvent::Desk(*i)) })
                )
                .child(
                    list().label(props.title).items(props.headlines).descriptions(props.details).empty(copy::SF_EMPTY()).variant(ListVariant::Rows)
                        .on_select(move |i: &u32| cx.emit(SectionFrontEvent::Open(*i)))
                )
        })
    })
}
