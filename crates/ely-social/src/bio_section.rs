//! 1884 BioSection: the about part of a profile: the bio folded to three lines, pronouns as tags, the place and join date, and the website as an outside link. (compose 514165b9)

use ely_nsh_base::{DescriptionListVariant, LinkVariant, Size, StackVariant, TagVariant, description_list, link, stack, tag, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BioSection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BioSectionProps {
    /// The bio.
    #[prop(default)]
    pub bio: Prop<SharedString>,
    /// The pronouns.
    #[prop(default)]
    pub pronouns: Prop<Vec<SharedString>>,
    /// The place and the join date.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// The website; empty shows none.
    #[prop(default)]
    pub website: Prop<SharedString>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<BioSectionVariant>,
}

/// The looks of [`BioSection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BioSectionVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`BioSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BioSectionEvent {
    /// The website was opened.
    Open,
}

/// the about part of a profile: the bio folded to three lines, pronouns as tags, the place and join date, and the website as an outside link.
#[component]
pub fn BioSection(props: BioSectionProps, cx: Scope<BioSectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tags = dynamic(move || stack().variant(StackVariant::Row).children(props.pronouns.get().into_iter().map(|p| tag().label(p).variant(TagVariant::Outline).size(Size::Small))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    truncate().text(props.bio).lines(3u32).more(copy::BS_MORE()).less(copy::BS_LESS())
                )
                .child(
                    tags
                )
                .child(
                    description_list().title(copy::BS_TITLE()).terms(split(copy::BS_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { BioSectionVariant::Rows => DescriptionListVariant::Rows, BioSectionVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    link().text(props.website).href(props.website).variant(LinkVariant::External).on_press(move || cx.emit(BioSectionEvent::Open))
                )
        })
    })
}
