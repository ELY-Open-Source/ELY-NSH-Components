//! 1997 ShowNotes: an episode's notes: the text folded open, the timestamps that jump the player, and the links mentioned. (compose 91068e5b)

use ely_nsh_base::{DividerVariant, HeadingVariant, LinkVariant, ListVariant, Size, StackVariant, divider, heading, link, list, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShowNotes`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShowNotesProps {
    /// The notes.
    #[prop(default)]
    pub notes: Prop<SharedString>,
    /// The timestamps.
    #[prop(default)]
    pub stamps: Prop<Vec<SharedString>>,
    /// What each timestamp covers.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// The links mentioned.
    #[prop(default)]
    pub links: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ShowNotesVariant>,
}

/// The looks of [`ShowNotes`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShowNotesVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ShowNotes`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShowNotesEvent {
    /// A timestamp was pressed.
    #[args(stamp)]
    Seek(u32),
    /// A link was pressed.
    #[args(link)]
    Link(u32),
}

/// an episode's notes: the text folded open, the timestamps that jump the player, and the links mentioned.
#[component]
pub fn ShowNotes(props: ShowNotesProps, cx: Scope<ShowNotesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let refs = dynamic(move || stack().variant(StackVariant::Column).children(props.links.get().into_iter().enumerate().map(move |(i, l)|
                link().text(l).href("").variant(LinkVariant::External).on_press(move || cx.emit(ShowNotesEvent::Link(i as u32))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SN_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    truncate().text(props.notes).lines(5u32).more(copy::SN_MORE()).less(copy::SN_LESS())
                )
                .child(
                    list().label(copy::SN_STAMPS()).items(props.stamps).descriptions(props.topics).empty(copy::SN_NO_STAMPS()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ShowNotesVariant::Rows => ListVariant::Rows, ShowNotesVariant::Cells => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(ShowNotesEvent::Seek(*i)))
                )
                .child(
                    divider().label(copy::SN_LINKS()).variant(DividerVariant::Dotted)
                )
                .child(
                    refs
                )
        })
    })
}
