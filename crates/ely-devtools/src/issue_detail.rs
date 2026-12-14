//! 1173 IssueDetail: one issue: its title and number with an open or closed badge, who it is assigned to, its labels and milestone, the report, the discussion, and a key to close or reopen it. (compose 849b3d11)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CommentThreadVariant, DescriptionListVariant, HeadingVariant, Size, StackVariant, badge, button, comment_thread, description_list, heading, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IssueDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IssueDetailProps {
    /// The issue's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its number.
    #[prop(default)]
    pub number: Prop<u32>,
    /// The opening report.
    #[prop(default)]
    pub report: Prop<SharedString>,
    /// Assignee, labels, milestone.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Each comment's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The comments, oldest first.
    #[prop(default)]
    pub comments: Prop<Vec<SharedString>>,
    /// Each comment's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Rows or cells for the facts.
    #[prop(default)]
    pub variant: Prop<IssueDetailVariant>,
}

/// The looks of [`IssueDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IssueDetailVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`IssueDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IssueDetailEvent {
    /// The issue was closed or reopened.
    #[args(closed)]
    Toggle(bool),
    /// A comment was sent.
    #[args(text)]
    Reply(String),
}

/// one issue: its title and number with an open or closed badge, who it is assigned to, its labels and milestone, the report, the discussion, and a key to close or reopen it.
#[component]
pub fn IssueDetail(props: IssueDetailProps, cx: Scope<IssueDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shut = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let word = |s: SharedString, b: bool| ely_nsh_base::copy::part(s, b as usize);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.title).index(Prop::bind(move || SharedString::from(copy::ID_NUMBER().replace("{n}", &props.number.get().to_string())))).variant(HeadingVariant::Title)
                        )
                        .child(
                            badge().label(Prop::bind(move || word(copy::ID_STATES(), shut.get()))).size(Size::Small).variant(Prop::bind(move || if shut.get() { BadgeVariant::Ink } else { BadgeVariant::Accent }))
                        )
                )
                .child(
                    description_list().title(copy::ID_ABOUT()).terms(split(copy::ID_TERMS())).details(props.facts)
                        .variant(Prop::bind(move || match props.variant.get() { IssueDetailVariant::Rows => DescriptionListVariant::Rows, IssueDetailVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    text().text(props.report)
                )
                .child(
                    comment_thread().label(copy::ID_THREAD()).authors(props.authors).comments(props.comments).times(props.times).labels(split(copy::ID_WORDS())).variant(CommentThreadVariant::Thread)
                        .on_reply(move |t: &String| cx.emit(IssueDetailEvent::Reply(t.clone())))
                )
                .child(
                    button().variant(ButtonVariant::Outline).size(Size::Small).label(Prop::bind(move || word(copy::ID_TOGGLE(), shut.get())))
                        .on_press(move || { shut.update(|s| *s = !*s); cx.emit(IssueDetailEvent::Toggle(shut.get())) })
                )
        })
    })
}
