//! TableOfContents: a page's sections as links, sub-sections indented a grid step per level; the section in view lights its LED.

use nsh_core::prelude::*;

use super::{
    nav_item::nav_item,
    tokens::{GRID, Size},
};
use crate::copy;

/// One section of a [`TableOfContents`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TocItem {
    /// Its anchor; `onOpen` reports it and `value` names the section in view.
    pub href: SharedString,
    /// Its heading.
    pub label: SharedString,
    /// Its depth: 0 a section, 1 a sub-section, and so on.
    pub level: u32,
}

/// The props of [`TableOfContents`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TableOfContentsProps {
    /// What screen readers call it; empty: the library's name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The sections, in page order.
    #[prop(default)]
    pub items: Prop<Vec<TocItem>>,
    /// The `href` of the section in view.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`TableOfContents`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TableOfContentsEvent {
    /// A section was pressed: its `href`, for the app to scroll to.
    #[args(href)]
    Open(SharedString),
}

/// The indent of a level, in points: three grid steps per level.
pub fn indent(level: u32) -> f32 {
    level as f32 * GRID.0 * 3.0
}

/// A navigation landmark of section links.
#[component]
pub fn TableOfContents(
    props: TableOfContentsProps,
    cx: Scope<TableOfContentsEvent>,
) -> impl IntoElement {
    let row = move |item: ReadSignal<TocItem>, _| {
        view().pl(move || px(indent(item.get().level))).child(
            nav_item()
                .text(move || item.get().label)
                .href(move || item.get().href)
                .current(move || item.with(|i| i.href == props.value.get()))
                .size(props.size)
                .on_open(move |href: &SharedString| {
                    cx.emit(TableOfContentsEvent::Open(href.clone()))
                }),
        )
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(move || {
            let l = props.label.get();
            if l.is_empty() {
                SharedString::from(copy::TOC_LABEL)
            } else {
                l
            }
        })
        .flex_col()
        .gap(px(4.0))
        .child(each(move || props.items.get(), |i| i.href.clone(), row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_indent_on_the_grid() {
        assert_eq!(indent(0), 0.0);
        assert_eq!(indent(2) % 4.0, 0.0);
        assert!(indent(2) > indent(1));
    }
}
