//! 1199 LogSearch: searching logs: a search bar scoped to all services or one, the matches counted by level, and the matching lines with time, service, level and message. (compose 849b3d11)

use ely_nsh_base::{BarChartVariant, DataTableVariant, SearchBarEvent, SearchBarVariant, Size, StackVariant, bar_chart, data_table, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LogSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LogSearchProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each line's service.
    #[prop(default)]
    pub sources: Prop<Vec<u32>>,
    /// Each line's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each line's level: 0 info, 1 warn, 2 error.
    #[prop(default)]
    pub levels: Prop<Vec<u32>>,
    /// Each line's message.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// A docked or inset bar.
    #[prop(default)]
    pub variant: Prop<LogSearchVariant>,
}

/// The looks of [`LogSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LogSearchVariant {
    /// Docked.
    #[default]
    Docked,
    /// Inset.
    Inset,
}

/// What a [`LogSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LogSearchEvent {
    /// A line was opened: its index.
    #[args(line)]
    Open(u32),
}

/// searching logs: a search bar scoped to all services or one, the matches counted by level, and the matching lines with time, service, level and message.
#[component]
pub fn LogSearch(props: LogSearchProps, cx: Scope<LogSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let scope = signal(0u32);
            let query = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.messages.with(|m| props.sources.with(|s| m.iter().enumerate().filter(|(i, x)| (scope.get() == 0 || s.get(*i).copied().unwrap_or(0) + 1 == scope.get()) && query.with(|q| q.is_empty() || x.to_lowercase().contains(&q.to_lowercase()))).map(|(i, _)| i).collect::<Vec<_>>()));
            let level = |l: u32| SharedString::from(ely_nsh_base::copy::parts(copy::LS_LEVELS()).into_iter().nth(l.min(2) as usize).unwrap_or_default());
            let rows = move || props.times.with(|t| props.services.with(|sv| props.sources.with(|s| props.levels.with(|l| props.messages.with(|m| keep().into_iter().map(|i| vec![
                t.get(i).cloned().unwrap_or_default(), sv.get(s.get(i).copied().unwrap_or(0) as usize).cloned().unwrap_or_default(), level(l.get(i).copied().unwrap_or(0)), m[i].clone()]).collect::<Vec<_>>())))));
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::LS_HINT()).scope_label(copy::LS_SCOPE()).submit(copy::LS_GO()).recent_heading(copy::LS_RECENT()).recent(Vec::<SharedString>::new()).clear(copy::LS_CLEAR())
                        .scopes(Prop::bind(move || std::iter::once(SharedString::from(copy::LS_ALL())).chain(props.services.get()).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { LogSearchVariant::Docked => SearchBarVariant::Docked, LogSearchVariant::Inset => SearchBarVariant::Inset }))
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(s, q) = e; scope.set(*s); query.set(q.clone()) })
                )
                .child(
                    bar_chart().label(copy::LS_CHART()).series(vec![SharedString::from(copy::LS_LINES())]).categories(split(copy::LS_LEVELS())).unit(copy::LS_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || vec![props.levels.with(|l| (0..3).map(|k| keep().into_iter().filter(|i| l.get(*i).copied().unwrap_or(0).min(2) == k).count() as f64).collect::<Vec<_>>())]))
                )
                .child(
                    data_table().label(copy::LS_LABEL()).columns(split(copy::LS_COLUMNS())).rows(Prop::bind(rows)).empty(copy::LS_EMPTY()).sort(copy::LS_SORT()).variant(DataTableVariant::Ledger).size(Size::Small)
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(LogSearchEvent::Open(*at as u32)) } })
                )
        })
    })
}
