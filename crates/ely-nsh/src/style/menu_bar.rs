//! MenuBar: a row of menus; once one is open the pointer moves it to the next. MegaMenu opens each as one wide panel of columns.

use std::rc::Rc;

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    button::{ButtonVariant, button},
    menu::{MenuEntry, MenuVariant, POPUP, item, menu, row, subtree, under},
    scroll_area::{ScrollAreaVariant, scroll_area},
    tokens::{LINE, SPACE, Size},
    typography::label,
};
use crate::alias;

/// The look of a [`MenuBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MenuBarVariant {
    /// Each top entry opens a menu; its submenus cascade.
    #[default]
    Default,
    /// Each top entry opens one panel: its entries are column headings over their own entries.
    Mega,
}

/// The props of [`MenuBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuBarProps {
    /// What screen readers call the bar.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The entries: those with no `parent` are the bar's menus.
    #[prop(default)]
    pub items: Prop<Vec<MenuEntry>>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<MenuBarVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`MenuBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuBarEvent {
    /// An entry was chosen: its `id`.
    Select(SharedString),
}

/// One wide panel: a column per heading, its entries under it; stacked on touch screens.
fn panel(
    items: Rc<Vec<MenuEntry>>,
    top: SharedString,
    size: Size,
    chosen: Rc<dyn Fn(SharedString)>,
) -> AnyElement {
    let desktop = is_desktop();
    under(&items, &top)
        .into_iter()
        .map(|heading| {
            let rows = under(&items, &heading.id).into_iter().map(|entry| {
                let chosen = chosen.clone();
                let id = entry.id.clone();
                item(&entry, size)
                    .on_select(move || chosen(id.clone()))
                    .children(row(&entry, size, false))
                    .into_element()
            });
            rows.fold(
                view()
                    .flex_col()
                    .gap(px(4.0))
                    .min_w(px(200.0))
                    .child(label(heading.label.clone()).px(px(12.0)).pb(px(8.0))),
                |column, r| column.child(r),
            )
            .into_element()
        })
        .fold(
            view()
                .gap(SPACE)
                .p(px(12.0))
                .when(desktop, |v| v.flex_row()),
            |v, column| v.child(column),
        )
        .into_element()
}

/// A menu bar: one stop of Tab whose arrows move between its menus.
#[component]
pub fn MenuBar(props: MenuBarProps, cx: Scope<MenuBarEvent>) -> impl IntoElement {
    let mega = props.variant.get_untracked() == MenuBarVariant::Mega;
    let one = move |top: ReadSignal<MenuEntry>| {
        // NSH's toolbar opens a hovered menu whatever its trigger says, so a disabled top is a plain disabled button.
        if top.get_untracked().disabled {
            return button()
                .label(move || top.get().label)
                .variant(ButtonVariant::Ghost)
                .size(props.size)
                .disabled(true)
                .into_element();
        }
        if mega {
            let trigger = button()
                .label(move || top.get().label)
                .variant(ButtonVariant::Ghost)
                .size(props.size)
                .disabled(move || top.get().disabled);
            nsh_base::menu()
                .placement(Placement::Bottom)
                .align(Align::Start)
                .offset(px(4.0))
                .popup_class(Some(SharedString::from(POPUP)))
                .trigger(trigger)
                .child(dynamic(move || {
                    let chosen: Rc<dyn Fn(SharedString)> =
                        Rc::new(move |id| cx.emit(MenuBarEvent::Select(id)));
                    panel(
                        Rc::new(props.items.get()),
                        top.get().id,
                        props.size.get(),
                        chosen,
                    )
                }))
                .into_element()
        } else {
            menu()
                .label(move || top.get().label)
                .items(move || props.items.with(|i| subtree(i, &top.get().id)))
                .variant(MenuVariant::Bar)
                .size(props.size)
                .disabled(move || top.get().disabled)
                .on_select(move |id: &SharedString| cx.emit(MenuBarEvent::Select(id.clone())))
                .into_element()
        }
    };
    let bar = nsh_base::toolbar()
        .accessibility_label(move || Some(props.label.get()))
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .px(px(12.0))
        .border_b(LINE)
        .border_color(move || theme().border)
        .child(each(
            move || props.items.with(|i| under(i, "")),
            |e| SharedString::from(format!("{}{}", e.disabled, e.id)),
            move |top, _| one(top),
        ));
    if is_desktop() {
        bar.into_element()
    } else {
        scroll_area()
            .variant(ScrollAreaVariant::Horizontal)
            .child(bar.flex_1())
            .into_element()
    }
}

alias!(
    MenuBar,
    MenuBarVariant::Mega,
    #[doc = "A menu bar whose menus open as wide panels of columns."]
    MegaMenu
);
