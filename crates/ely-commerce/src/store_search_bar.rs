//! 0608 StoreSearchBar: the store's search across departments: scope tabs, the recent searches under the field, and a camera key that searches by a photo. (compose bb3b4726)

use ely_nsh_base::{IconButtonVariant, IconGlyph, SearchBarEvent, SearchBarVariant, StackVariant, icon_button, search_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StoreSearchBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StoreSearchBarProps {
    /// The departments to search in.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// The recent searches.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// Docked or inset bar.
    #[prop(default)]
    pub variant: Prop<StoreSearchBarVariant>,
}

/// The looks of [`StoreSearchBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StoreSearchBarVariant {
    /// A docked bar.
    #[default]
    Docked,
    /// An inset bar.
    Inset,
}

/// What a [`StoreSearchBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StoreSearchBarEvent {
    /// A search was run.
    #[args(scope, query)]
    Search(u32, String),
    /// A search by photo was asked for.
    Photo,
}

/// the store's search across departments: scope tabs, the recent searches under the field, and a camera key that searches by a photo.
#[component]
pub fn StoreSearchBar(props: StoreSearchBarProps, cx: Scope<StoreSearchBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    search_bar().placeholder(copy::SB_PLACEHOLDER()).scopes(props.scopes).scope_label(copy::SB_SCOPES()).submit(copy::SB_SUBMIT())
                        .recent_heading(copy::SB_RECENT()).recent(props.recent).clear(copy::SB_CLEAR())
                        .variant(Prop::bind(move || match props.variant.get() { StoreSearchBarVariant::Docked => SearchBarVariant::Docked, StoreSearchBarVariant::Inset => SearchBarVariant::Inset }))
                        .on_search(move |e: &SearchBarEvent| { let SearchBarEvent::Search(scope, q) = e; cx.emit(StoreSearchBarEvent::Search(*scope, q.clone())) })
                )
                .child(
                    icon_button().glyph(IconGlyph::Camera).label(copy::SB_PHOTO()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(StoreSearchBarEvent::Photo))
                )
        })
    })
}
