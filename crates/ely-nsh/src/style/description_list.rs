//! DescriptionList: terms and their values; side by side on a desktop, each term over its value on a phone.

use nsh_core::{element::is_desktop, geometry::relative, prelude::*};

use super::{
    tokens::SPACE,
    typography::{label, value},
};

/// One term and its value in a [`DescriptionList`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct DescriptionItem {
    /// The property, uppercased.
    pub term: SharedString,
    /// Its value, monospace.
    pub value: SharedString,
}

/// The look of a [`DescriptionList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DescriptionListVariant {
    /// One term per row.
    #[default]
    Default,
    /// Two terms per row on a desktop.
    Columns,
}

/// The props of [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// What screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The terms and values, in order.
    #[prop(default)]
    pub items: Prop<Vec<DescriptionItem>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DescriptionListVariant>,
}

/// Width of the term column on a desktop.
const TERM: f32 = 160.0;

/// Terms set apart from values by alignment and space, no rules.
#[component]
pub fn DescriptionList(props: DescriptionListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let columns = move || desktop && props.variant.get() == DescriptionListVariant::Columns;
    let entry = move |item: ReadSignal<DescriptionItem>, _: ReadSignal<usize>| {
        let term = label(move || item.get().term);
        let term = if desktop {
            term.w(px(TERM)).flex_shrink(0.0)
        } else {
            term
        };
        let pair = view()
            .py(px(6.0))
            .w(move || Length::Definite(relative(if columns() { 0.5 } else { 1.0 })))
            .gap(if desktop { SPACE } else { px(4.0) });
        let pair = if desktop {
            pair.flex_row().items_baseline()
        } else {
            pair.flex_col()
        };
        pair.child(term)
            .child(value(move || item.get().value).flex_1())
    };
    view()
        .flex_row()
        .flex_wrap()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(each(move || props.items.get(), |i| i.term.clone(), entry))
}
