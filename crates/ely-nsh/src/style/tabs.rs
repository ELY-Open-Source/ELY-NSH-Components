//! Tabs: a tab list of the library's tabs over the panel the app shows; SegmentedNav sets the tabs as equal segments in one hairline frame.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    scroll_area::{ScrollAreaVariant, scroll_area},
    tab::tab,
    tokens::{LINE, RADIUS, SPACE, Size},
};
use crate::{alias, headless::motion::QUICK_MS};

/// One tab of [`Tabs`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TabsItem {
    /// What a change reports and `value` names.
    pub id: SharedString,
    /// The tab's text, uppercased; also what screen readers say.
    pub label: SharedString,
}

/// The look of [`Tabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TabsVariant {
    /// Tabs on a hairline; the selected one underlined in the accent.
    #[default]
    Default,
    /// Equal segments in one hairline frame; the selected one filled.
    Segmented,
}

/// The props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// What screen readers call the group around the tabs.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The tabs, in order.
    #[prop(default)]
    pub items: Prop<Vec<TabsItem>>,
    /// The selected tab's `id`; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The selected tab's panel.
    pub children: Prop<Children>,
}

/// The events of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// A tab was pressed or reached by the arrows: its `id`.
    Change(SharedString),
}

/// A tab list and the panel under it; the arrows move between tabs and select as they go.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let segmented = props.variant.get_untracked() == TabsVariant::Segmented;
    let desktop = is_desktop();
    let one = move |item: ReadSignal<TabsItem>| {
        let on = move || item.with(|i| i.id == props.value.get());
        let face = tab()
            .text(move || item.get().label)
            .selected(on)
            .size(props.size)
            .on_press(move || cx.emit(TabsEvent::Change(item.get_untracked().id)));
        if segmented {
            view()
                .flex_1()
                .min_w(px(if desktop { 0.0 } else { 44.0 }))
                .bg(move || {
                    if on() {
                        theme().muted
                    } else {
                        theme().background
                    }
                })
                .transition_colors()
                .duration(QUICK_MS)
                .child(face)
                .into_element()
        } else {
            face.into_element()
        }
    };
    let list = nsh_base::tabs().flex_row().child(each(
        move || props.items.get(),
        |i| i.id.clone(),
        move |item, _| one(item),
    ));
    let list = if segmented {
        list.rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .overflow_hidden()
    } else {
        list.border_b(LINE).border_color(move || theme().border)
    };
    // Off desktops a row too long for the screen scrolls sideways; the platform brings the focused tab into view.
    let list = if desktop {
        list.into_element()
    } else {
        scroll_area()
            .variant(ScrollAreaVariant::Horizontal)
            .child(list.flex_1())
            .into_element()
    };
    view()
        .flex_col()
        .gap(SPACE)
        .child(
            view()
                .role(AccessibilityRole::Group)
                .label(props.label)
                .child(list),
        )
        .child(view().child(props.children))
}

alias!(
    Tabs,
    TabsVariant::Segmented,
    #[doc = "Navigation between views as equal segments in one frame."]
    SegmentedNav
);
