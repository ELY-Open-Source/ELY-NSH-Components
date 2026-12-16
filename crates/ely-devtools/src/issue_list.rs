//! 1172 IssueList: a repository's issues: a switch between open and closed with their counts, a key for a new issue, a find field, and the issues with their number and labels. (compose 82517136)

use ely_nsh_base::{ButtonVariant, ListVariant, Size, StackVariant, button, list, search_field, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IssueList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IssueListProps {
    /// Each issue's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each issue's number.
    #[prop(default)]
    pub numbers: Prop<Vec<u32>>,
    /// Each issue's labels, as one line.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// The indexes of the closed issues.
    #[prop(default)]
    pub closed: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<IssueListVariant>,
}

/// The looks of [`IssueList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IssueListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`IssueList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IssueListEvent {
    /// An issue was opened: its index.
    #[args(issue)]
    Open(u32),
    /// A new issue was asked for.
    New,
}

/// a repository's issues: a switch between open and closed with their counts, a key for a new issue, a find field, and the issues with their number and labels.
#[component]
pub fn IssueList(props: IssueListProps, cx: Scope<IssueListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let view = signal(0u32);
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shut = move |i: usize| props.closed.with(|c| c.contains(&(i as u32)));
            let keep = move || props.titles.with(|t| t.iter().enumerate().filter(|(i, x)| shut(*i) == (view.get() == 1) && query.with(|q| q.is_empty() || x.to_lowercase().contains(&q.to_lowercase()))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_nav().label(copy::IL_VIEWS()).items(split(copy::IL_STATES())).current(Prop::bind(move || view.get())).size(Size::Small)
                                .counts(Prop::bind(move || props.titles.with(|t| { let c = props.closed.with(|c| c.len()); vec![SharedString::from((t.len() - c.min(t.len())).to_string()), SharedString::from(c.to_string())] })))
                                .on_change(move |i: &u32| view.set(*i))
                        )
                        .child(
                            button().label(copy::IL_NEW()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(IssueListEvent::New))
                        )
                )
                .child(
                    search_field().label(copy::IL_FIND()).placeholder(copy::IL_FIND_HINT()).clear(copy::IL_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    list().label(copy::IL_LABEL()).empty(copy::IL_NONE()).size(Size::Small)
                        .items(Prop::bind(move || props.titles.with(|t| keep().into_iter().map(|i| t[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.numbers.with(|n| props.tags.with(|g| keep().into_iter().map(|i| SharedString::from(copy::IL_LINE().replace("{n}", &n.get(i).copied().unwrap_or(0).to_string()).replace("{labels}", &g.get(i).cloned().unwrap_or_default()))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { IssueListVariant::Rows => ListVariant::Rows, IssueListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(IssueListEvent::Open(*at as u32)) } })
                )
        })
    })
}
