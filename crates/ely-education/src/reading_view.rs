//! 0938 ReadingView: a reading, one section at a time: its contents down the side, the section's heading and text, a page or card look for the text, and keys to turn the page. (compose 06b0671c)

use ely_nsh_base::{HeadingVariant, PaginationVariant, Size, StackVariant, TableOfContentsVariant, TextVariant, heading, pagination, segmented_control, stack, table_of_contents, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReadingView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReadingViewProps {
    /// The reading's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The section headings.
    #[prop(default)]
    pub headings: Prop<Vec<SharedString>>,
    /// Each section's text.
    #[prop(default)]
    pub bodies: Prop<Vec<SharedString>>,
    /// Rail or numbered contents.
    #[prop(default)]
    pub variant: Prop<ReadingViewVariant>,
}

/// The looks of [`ReadingView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReadingViewVariant {
    /// A rail.
    #[default]
    Rail,
    /// Numbered.
    Numbered,
}

/// What a [`ReadingView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReadingViewEvent {
    /// Another section was opened.
    #[args(section)]
    Page(u32),
}

/// a reading, one section at a time: its contents down the side, the section's heading and text, a page or card look for the text, and keys to turn the page.
#[component]
pub fn ReadingView(props: ReadingViewProps, cx: Scope<ReadingViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let look = signal(0u32);
            let go = move |i: u32| { at.set(i); cx.emit(ReadingViewEvent::Page(i)) };
            stack().variant(StackVariant::Row)
                .child(
                    table_of_contents().title(props.title).headings(props.headings).levels(Prop::bind(move || props.headings.with(|h| vec![0u32; h.len()]))).current(Prop::bind(move || at.get())).label(copy::RV_CONTENTS())
                        .variant(Prop::bind(move || match props.variant.get() { ReadingViewVariant::Rail => TableOfContentsVariant::Rail, ReadingViewVariant::Numbered => TableOfContentsVariant::Numbered }))
                        .on_jump(move |i: &u32| go(*i))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_control().label(copy::RV_LOOK()).items(split(copy::RV_LOOKS())).value(Prop::bind(move || look.get())).size(Size::Small).on_change(move |i: &u32| look.set(*i))
                        )
                        .child(
                            heading().text(Prop::bind(move || props.headings.with(|h| h.get(at.get() as usize).cloned().unwrap_or_default()))).variant(HeadingVariant::Title)
                        )
                        .child(
                            text().text(Prop::bind(move || props.bodies.with(|b| b.get(at.get() as usize).cloned().unwrap_or_default()))).variant(Prop::bind(move || if look.get() == 0 { TextVariant::Body } else { TextVariant::Card }))
                        )
                        .child(
                            pagination().page(Prop::bind(move || at.get() + 1)).total(Prop::bind(move || props.headings.with(|h| h.len() as u32))).label(copy::RV_PAGES()).previous(copy::RV_PREVIOUS()).next(copy::RV_NEXT()).page_label(copy::RV_PAGE()).ellipsis(copy::RV_ELLIPSIS()).variant(PaginationVariant::Compact)
                                .on_change(move |p: &u32| go(p.saturating_sub(1)))
                        )
                )
        })
    })
}
