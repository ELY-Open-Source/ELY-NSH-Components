//! 2505 CommunityReports: tip-offs from the public: a search over them, each report with its latest line, time and unread count, pinned and muted ones marked. (compose 13cd6e1b)

use ely_nsh_base::{ConversationListVariant, PanelVariant, conversation_list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommunityReports`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommunityReportsProps {
    /// Each report's subject.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each report's latest line.
    #[prop(default)]
    pub previews: Prop<Vec<SharedString>>,
    /// Each report's latest time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each report's unread lines.
    #[prop(default)]
    pub unread: Prop<Vec<u32>>,
    /// Each report: 1 pinned, 2 muted, 3 both.
    #[prop(default)]
    pub marks: Prop<Vec<u32>>,
    /// Rows or dense rows.
    #[prop(default)]
    pub variant: Prop<CommunityReportsVariant>,
}

/// The looks of [`CommunityReports`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommunityReportsVariant {
    /// Rows.
    #[default]
    Rows,
    /// Dense rows.
    Dense,
}

/// What a [`CommunityReports`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommunityReportsEvent {
    /// A report was opened.
    #[args(report)]
    Open(u32),
}

/// tip-offs from the public: a search over them, each report with its latest line, time and unread count, pinned and muted ones marked.
#[component]
pub fn CommunityReports(props: CommunityReportsProps, cx: Scope<CommunityReportsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CQ_TITLE()).meta(Prop::bind(move || SharedString::from(copy::CQ_UNREAD().replace("{n}", &props.unread.with(|u| u.iter().sum::<u32>()).to_string())))).variant(PanelVariant::Inset)
                .child(
                    conversation_list().label(copy::CQ_LIST()).names(props.titles).previews(props.previews).times(props.times).unread(props.unread).marks(props.marks).labels(split(copy::CQ_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CommunityReportsVariant::Rows => ConversationListVariant::Rows, CommunityReportsVariant::Dense => ConversationListVariant::Dense }))
                        .on_select(move |i: &u32| cx.emit(CommunityReportsEvent::Open(*i)))
                )
        })
    })
}
