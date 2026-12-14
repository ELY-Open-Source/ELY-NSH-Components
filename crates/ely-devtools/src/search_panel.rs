//! 1259 SearchPanel: searching a workspace: the query, a match case chip, a count of matches and files, and each matching line under its file with the match marked. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, HighlightVariant, Size, StackVariant, TextVariant, button, chip_select, highlight, search_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SearchPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SearchPanelProps {
    /// The first query.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// The files searched.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each line's file.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// The lines searched.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each line's number.
    #[prop(default)]
    pub numbers: Prop<Vec<u32>>,
    /// Filled or underlined marks.
    #[prop(default)]
    pub variant: Prop<SearchPanelVariant>,
}

/// The looks of [`SearchPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SearchPanelVariant {
    /// Filled.
    #[default]
    Fill,
    /// Underlined.
    Underline,
}

/// What a [`SearchPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchPanelEvent {
    /// A matching line was opened.
    #[args(line)]
    Open(u32),
}

/// searching a workspace: the query, a match case chip, a count of matches and files, and each matching line under its file with the match marked.
#[component]
pub fn SearchPanel(props: SearchPanelProps, cx: Scope<SearchPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(props.query.get_untracked().to_string());
            effect(move || query.set(props.query.get().to_string()));
            let case = signal(Vec::<String>::new());
            let hits = move || props.lines.with(|l| query.with(|q| { let exact = case.with(|c| !c.is_empty()); (0..l.len()).filter(|i| !q.is_empty() && if exact { l[*i].contains(q.as_str()) } else { l[*i].to_lowercase().contains(&q.to_lowercase()) }).collect::<Vec<_>>() }));
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(hits().into_iter().map(move |i| stack().variant(StackVariant::Row)
                .child(text().variant(TextVariant::Muted).text(SharedString::from(copy::SE_WHERE().replace("{file}", &props.files.with(|f| f.get(props.owners.with(|o| o.get(i).copied().unwrap_or(0)) as usize).cloned().unwrap_or_default())).replace("{line}", &props.numbers.with(|n| n.get(i).copied().unwrap_or(0)).to_string()))))
                .child(highlight().text(props.lines.with(|l| l[i].clone())).query(SharedString::from(query.get()))
                    .variant(match props.variant.get() { SearchPanelVariant::Fill => HighlightVariant::Fill, SearchPanelVariant::Underline => HighlightVariant::Underline }))
                .child(button().label(copy::SE_OPEN()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(SearchPanelEvent::Open(i as u32)))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::SE_FIND()).value(props.query).placeholder(copy::SE_FIND_HINT()).clear(copy::SE_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                        )
                        .child(
                            chip_select().label(copy::SE_OPTIONS()).items(Prop::bind(move || vec![SharedString::from(copy::SE_CASE())])).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| case.set(v.clone()))
                        )
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::SE_COUNT().replace("{n}", &hits().len().to_string()).replace("{files}", &props.owners.with(|o| { let h = hits(); h.iter().enumerate().filter(|(k, i)| !h[..*k].iter().any(|j| o.get(*j) == o.get(**i))).count() }).to_string()))))
                )
                .child(
                    rows
                )
        })
    })
}
