//! SideBar: grouped navigation in a column; NavigationRail stacks an LED over each label in a narrow column; TabBar sets them in a row at the bottom.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    nav_item::{NavItemVariant, nav_item},
    tokens::{LINE, SPACE, SPACE_SMALL, Size},
    typography::label,
};
use crate::alias;

/// One destination of a [`SideBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SideBarItem {
    /// Where it goes; `onOpen` reports it and `value` names the current one.
    pub href: SharedString,
    /// Its words; also what screen readers say.
    pub label: SharedString,
    /// Its section heading; adjacent items of one group share it. Empty: none. Shown only in the default look.
    pub group: SharedString,
}

/// The look of a [`SideBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SideBarVariant {
    /// Rows under uppercase section headings, a hairline at the right.
    #[default]
    Default,
    /// A narrow column of LEDs over labels, a hairline at the right.
    Rail,
    /// A row of LEDs over labels at the bottom, a hairline at the top, above the safe area.
    TabBar,
}

/// The props of [`SideBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SideBarProps {
    /// What screen readers call the navigation.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The destinations, in order.
    #[prop(default)]
    pub items: Prop<Vec<SideBarItem>>,
    /// The current item's `href`.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<SideBarVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`SideBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SideBarEvent {
    /// An item was pressed: its `href`, for the app to open.
    #[args(href)]
    Open(SharedString),
}

/// Whether the item at `at` starts a new section.
pub fn heads(items: &[SideBarItem], at: usize) -> bool {
    !items[at].group.is_empty() && (at == 0 || items[at - 1].group != items[at].group)
}

/// A navigation landmark of links; the current one lights its LED.
#[component]
pub fn SideBar(props: SideBarProps, cx: Scope<SideBarEvent>) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let look = if variant == SideBarVariant::Default {
        NavItemVariant::Default
    } else {
        NavItemVariant::Stacked
    };
    let row = move |item: ReadSignal<SideBarItem>, at: ReadSignal<usize>| {
        let link = nav_item()
            .text(move || item.get().label)
            .href(move || item.get().href)
            .current(move || item.with(|i| i.href == props.value.get()))
            .variant(look)
            .size(props.size)
            .on_open(move |href: &SharedString| cx.emit(SideBarEvent::Open(href.clone())));
        match variant {
            SideBarVariant::Default => view()
                .flex_col()
                .child(when(
                    move || {
                        props
                            .items
                            .with(|i| at.get() < i.len() && heads(i, at.get()))
                    },
                    move || {
                        label(move || item.get().group)
                            .pt(SPACE)
                            .pb(px(8.0))
                            .px(px(18.0))
                    },
                ))
                .child(link)
                .into_element(),
            SideBarVariant::Rail => link.into_element(),
            SideBarVariant::TabBar => view().flex_1().child(link).into_element(),
        }
    };
    let list = view().child(each(move || props.items.get(), |i| i.href.clone(), row));
    let nav = view()
        .role(AccessibilityRole::Navigation)
        .label(props.label)
        .bg(move || theme().background)
        .border_color(move || theme().border);
    match variant {
        SideBarVariant::Default => nav
            .flex_col()
            .w(px(264.0))
            .p(SPACE_SMALL)
            .border_r(LINE)
            .child(list.flex_col().gap(px(4.0))),
        SideBarVariant::Rail => nav
            .flex_col()
            .items_center()
            .w(px(88.0))
            .py(SPACE_SMALL)
            .border_r(LINE)
            .child(list.flex_col().gap(px(8.0))),
        SideBarVariant::TabBar => nav
            .w_full()
            .border_t(LINE)
            .pt(px(4.0))
            .pb_safe_area_plus(px(4.0))
            .child(list.flex_row()),
    }
}

alias!(
    SideBar,
    SideBarVariant::Rail,
    #[doc = "A narrow column of destinations, an LED over each label."]
    NavigationRail
);
alias!(
    SideBar,
    SideBarVariant::TabBar,
    #[doc = "A row of destinations at the bottom of the screen, an LED over each label."]
    TabBar
);

#[cfg(test)]
mod tests {
    use super::*;

    fn item(group: &'static str) -> SideBarItem {
        SideBarItem {
            group: group.into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_heading_starts_each_run_of_one_group() {
        let items = [item("A"), item("A"), item("B"), item(""), item("B")];
        let heads: Vec<bool> = (0..items.len()).map(|i| super::heads(&items, i)).collect();
        assert_eq!(heads, [true, false, true, false, true]);
    }
}
