//! 2617 TemplateMarketplace: workflow templates to start from: a search by category, a card for each template with its uses, and pages of more. (compose 20975926)

use ely_nsh_base::{CardGridVariant, PaginationVariant, SearchBarEvent, SearchBarVariant, StackVariant, card_grid, pagination, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TemplateMarketplace`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TemplateMarketplaceProps {
    /// The categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Each template.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// How often each is used.
    #[prop(default)]
    pub uses: Prop<Vec<SharedString>>,
    /// How many pages there are.
    #[prop(default)]
    pub pages: Prop<u32>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<TemplateMarketplaceVariant>,
}

/// The looks of [`TemplateMarketplace`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TemplateMarketplaceVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`TemplateMarketplace`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TemplateMarketplaceEvent {
    /// A template was opened.
    #[args(template)]
    Open(u32),
    /// A search was run.
    #[args(category, query)]
    Search(u32, String),
    /// A page was picked.
    #[args(page)]
    Page(u32),
}

/// workflow templates to start from: a search by category, a card for each template with its uses, and pages of more.
#[component]
pub fn TemplateMarketplace(props: TemplateMarketplaceProps, cx: Scope<TemplateMarketplaceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let page = signal(1u32);
            stack().variant(StackVariant::Column)
                .child(
                    search_bar().placeholder(copy::TM_HINT()).scopes(props.categories).scope_label(copy::TM_SCOPES()).submit(copy::TM_SEARCH()).recent_heading(copy::TM_RECENT()).clear(copy::TM_CLEAR()).variant(SearchBarVariant::Inset)
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(c, q) = e; cx.emit(TemplateMarketplaceEvent::Search(*c, q.clone())) })
                )
                .child(
                    card_grid().label(copy::TM_TITLE()).titles(props.titles).meta(props.uses)
                        .variant(Prop::bind(move || match props.variant.get() { TemplateMarketplaceVariant::Grid => CardGridVariant::Grid, TemplateMarketplaceVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(TemplateMarketplaceEvent::Open(*i)))
                )
                .child(
                    pagination().page(Prop::bind(move || page.get())).total(props.pages).label(copy::TM_PAGES()).previous(copy::TM_PREVIOUS()).next(copy::TM_NEXT()).page_label(copy::TM_PAGE()).ellipsis(copy::TM_ELLIPSIS())
                        .variant(PaginationVariant::Cells).on_change(move |p: &u32| { page.set(*p); cx.emit(TemplateMarketplaceEvent::Page(*p)) })
                )
        })
    })
}
