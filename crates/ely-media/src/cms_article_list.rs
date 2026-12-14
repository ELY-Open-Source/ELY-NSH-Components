//! 2052 CmsArticleList: the newsroom's stories: a search, a state filter and a sort over a ledger of title, author, section, state and time, paged. (compose 91068e5b)

use ely_nsh_base::{DataTableVariant, PaginationVariant, SearchFieldVariant, SegmentedControlVariant, Size, StackVariant, data_table, pagination, search_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CmsArticleList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CmsArticleListProps {
    /// The stories: title, author, section, state, updated.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// How many pages there are.
    #[prop(default)]
    pub pages: Prop<u32>,
    /// A ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<CmsArticleListVariant>,
}

/// The looks of [`CmsArticleList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CmsArticleListVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Striped.
    Striped,
}

/// What a [`CmsArticleList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CmsArticleListEvent {
    /// The search was sent.
    #[args(query)]
    Search(String),
    /// The state filter changed.
    #[args(state)]
    Filter(u32),
    /// A story was opened.
    #[args(story)]
    Open(u32),
    /// The page changed.
    #[args(page)]
    Page(u32),
}

/// the newsroom's stories: a search, a state filter and a sort over a ledger of title, author, section, state and time, paged.
#[component]
pub fn CmsArticleList(props: CmsArticleListProps, cx: Scope<CmsArticleListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let state = signal(0u32);
            let page = signal(1u32);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::KA_SEARCH()).placeholder(copy::KA_SEARCH_HINT()).clear(copy::KA_CLEAR()).variant(SearchFieldVariant::Outline).size(Size::Small)
                        .on_submit(move |q: &String| cx.emit(CmsArticleListEvent::Search(q.clone())))
                )
                .child(
                    segmented_control().label(copy::KA_STATE()).items(split(copy::KA_STATES())).value(Prop::bind(move || state.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| { state.set(*i); cx.emit(CmsArticleListEvent::Filter(*i)) })
                )
                .child(
                    data_table().label(copy::KA_LABEL()).columns(split(copy::KA_COLUMNS())).rows(props.rows).empty(copy::KA_EMPTY()).sort(copy::KA_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CmsArticleListVariant::Ledger => DataTableVariant::Ledger, CmsArticleListVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(CmsArticleListEvent::Open(*i)))
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(props.pages).label(copy::KA_PAGES()).previous(copy::KA_PREVIOUS()).next(copy::KA_NEXT()).page_label(copy::KA_PAGE()).ellipsis(copy::KA_MORE()).variant(PaginationVariant::Compact)
                        .on_change(move |p: &u32| { page.set(*p); cx.emit(CmsArticleListEvent::Page(*p)) })
                )
        })
    })
}
