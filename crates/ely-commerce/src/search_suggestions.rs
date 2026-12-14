//! 0609 SearchSuggestions: suggestions under the search field as you type, each with its department; a row searches it, its arrow copies it up into the field. (compose bb3b4726)

use ely_nsh_base::{IconButtonVariant, IconGlyph, SearchFieldVariant, Size, StackVariant, TextVariant, icon_button, menu_item, search_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SearchSuggestions`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SearchSuggestionsProps {
    /// The suggested searches.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each suggestion's department.
    #[prop(default)]
    pub departments: Prop<Vec<SharedString>>,
    /// Outlined or quiet field.
    #[prop(default)]
    pub variant: Prop<SearchSuggestionsVariant>,
}

/// The looks of [`SearchSuggestions`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SearchSuggestionsVariant {
    /// An outlined field.
    #[default]
    Outline,
    /// A quiet field.
    Quiet,
}

/// What a [`SearchSuggestions`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchSuggestionsEvent {
    /// A suggestion was searched.
    #[args(term)]
    Pick(String),
}

/// suggestions under the search field as you type, each with its department; a row searches it, its arrow copies it up into the field.
#[component]
pub fn SearchSuggestions(props: SearchSuggestionsProps, cx: Scope<SearchSuggestionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let rows = dynamic(move || {
                let q = query.get().to_lowercase();
                let hits = props.terms.get().into_iter().enumerate().filter(|(_, t)| t.to_lowercase().contains(&q)).collect::<Vec<_>>();
                if hits.is_empty() { return text().text(copy::SS_NONE()).variant(TextVariant::Muted).into_element(); }
                stack().variant(StackVariant::Column).children(hits.into_iter().map(|(i, term)| {
                    let (a, b) = (term.clone(), term.clone());
                    stack().variant(StackVariant::Row)
                        .child(menu_item().label(term).description(props.departments.with(|d| d.get(i).cloned().unwrap_or_default())).on_select(move || cx.emit(SearchSuggestionsEvent::Pick(a.to_string()))))
                        .child(icon_button().glyph(IconGlyph::ArrowUpRight).label(SharedString::from(copy::SS_FILL().replace("{term}", &b))).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || query.set(b.clone())))
                })).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::SS_LABEL()).value(Prop::bind(move || query.get())).placeholder(copy::SS_PLACEHOLDER()).clear(copy::SS_CLEAR())
                        .variant(Prop::bind(move || match props.variant.get() { SearchSuggestionsVariant::Outline => SearchFieldVariant::Outline, SearchSuggestionsVariant::Quiet => SearchFieldVariant::Quiet }))
                        .on_change(move |q: &String| query.set(q.clone().into())).on_clear(move || query.set(SharedString::default()))
                )
                .child(
                    rows
                )
        })
    })
}
