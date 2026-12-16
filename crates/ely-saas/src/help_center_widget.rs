//! 1140 HelpCenterWidget: help from inside the product: a key that opens a pane with a search, the articles that match with a line on each, and a key to reach a person. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, PopoverVariant, Size, button, list, popover, search_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HelpCenterWidget`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HelpCenterWidgetProps {
    /// The articles.
    #[prop(default)]
    pub articles: Prop<Vec<SharedString>>,
    /// A line on each article.
    #[prop(default)]
    pub summaries: Prop<Vec<SharedString>>,
    /// A card or ink pane.
    #[prop(default)]
    pub variant: Prop<HelpCenterWidgetVariant>,
}

/// The looks of [`HelpCenterWidget`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HelpCenterWidgetVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`HelpCenterWidget`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HelpCenterWidgetEvent {
    /// An article was opened.
    #[args(article)]
    Open(u32),
    /// Reaching a person was asked for.
    Contact,
}

/// help from inside the product: a key that opens a pane with a search, the articles that match with a line on each, and a key to reach a person.
#[component]
pub fn HelpCenterWidget(props: HelpCenterWidgetProps, cx: Scope<HelpCenterWidgetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || props.articles.with(|a| a.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase())).map(|(i, _)| i).collect::<Vec<_>>());
            popover().trigger(copy::HC_OPEN()).title(copy::HC_TITLE()).close(copy::HC_CLOSE())
                .variant(Prop::bind(move || match props.variant.get() { HelpCenterWidgetVariant::Card => PopoverVariant::Card, HelpCenterWidgetVariant::Ink => PopoverVariant::Ink }))
                .child(
                    search_field().label(copy::HC_FIND()).placeholder(copy::HC_FIND_HINT()).clear(copy::HC_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    list().label(copy::HC_ARTICLES()).empty(copy::HC_NONE()).size(Size::Small)
                        .items(Prop::bind(move || props.articles.with(|a| keep().into_iter().map(|i| a[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.summaries.with(|s| keep().into_iter().map(|i| s.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(HelpCenterWidgetEvent::Open(*at as u32)) } })
                )
                .child(
                    button().label(copy::HC_CONTACT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(HelpCenterWidgetEvent::Contact))
                )
        })
    })
}
