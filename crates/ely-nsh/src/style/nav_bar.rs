//! NavBar: the bar atop a view: back, the view's title, its actions at the right; the title centers on phones.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use crate::copy;

use super::{
    button::{ButtonVariant, button},
    button_group::{ButtonGroupVariant, button_group},
    menu::{MenuEntry, menu},
    tokens::{LINE, SPACE, Size},
    typography::title,
};

/// One action at the right of a [`NavBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct NavBarAction {
    /// What a press reports.
    pub id: SharedString,
    /// The button's text, uppercased; also what screen readers say.
    pub label: SharedString,
}

/// The props of [`NavBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NavBarProps {
    /// The view's title, a heading for screen readers.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The back button's text; empty shows no back button.
    #[prop(default)]
    pub back: Prop<SharedString>,
    /// The actions at the right, in order.
    #[prop(default)]
    pub actions: Prop<Vec<NavBarAction>>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`NavBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NavBarEvent {
    /// The back button was pressed.
    Back,
    /// An action was pressed: its `id`.
    Action(SharedString),
}

/// Height of the bar per step.
fn height(size: Size) -> f32 {
    match size {
        Size::Small => 48.0,
        Size::Default => 56.0,
        Size::Large => 64.0,
    }
}

/// A header: back at the left and the actions grouped at the right, the title between them on desktops and on its own line under them on phones; a hairline under it.
#[component]
pub fn NavBar(props: NavBarProps, cx: Scope<NavBarEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let back = when(
        move || !props.back.get().is_empty(),
        move || {
            button()
                .label(props.back)
                .variant(ButtonVariant::Back)
                .size(props.size)
                .on_press(move || cx.emit(NavBarEvent::Back))
        },
    );
    let heading = title(props.title).role(AccessibilityRole::Header);
    let actions = button_group()
        .label(props.title)
        .variant(ButtonGroupVariant::Tight)
        .child(each(
            move || props.actions.get(),
            |a| a.id.clone(),
            move |a, _| {
                button()
                    .label(move || a.get().label)
                    .variant(ButtonVariant::Ghost)
                    .size(props.size)
                    .on_press(move || cx.emit(NavBarEvent::Action(a.get_untracked().id)))
            },
        ));
    let bar = view()
        .w_full()
        .px(SPACE)
        .pt_safe_area()
        .border_b(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background);
    if desktop {
        return bar
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .min_h(move || px(height(props.size.get())))
            .child(back)
            .child(heading.flex_1())
            .child(actions)
            .into_element();
    }
    // Phones: one action shows as itself, more fold into one menu; long labels truncate instead of running off the screen.
    let folded = dynamic(move || {
        let list = props.actions.get();
        if list.len() <= 1 {
            return list
                .into_iter()
                .map(|a| {
                    let id = a.id.clone();
                    button()
                        .label(a.label)
                        .variant(ButtonVariant::Ghost)
                        .size(props.size)
                        .on_press(move || cx.emit(NavBarEvent::Action(id.clone())))
                        .into_element()
                })
                .fold(view().min_w(px(0.0)), |v, b| v.child(b))
                .into_element();
        }
        menu()
            .label(copy::NAV_BAR_MORE)
            .size(props.size)
            .items(
                list.into_iter()
                    .map(|a| MenuEntry {
                        id: a.id,
                        label: a.label,
                        ..Default::default()
                    })
                    .collect::<Vec<_>>(),
            )
            .on_select(move |id: &SharedString| cx.emit(NavBarEvent::Action(id.clone())))
            .into_element()
    });
    bar.flex_col()
        .pb(px(12.0))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .min_h(move || px(height(props.size.get())))
                .child(view().min_w(px(0.0)).flex_shrink(1.0).child(back))
                .child(view().flex_1())
                .child(view().min_w(px(0.0)).flex_shrink(1.0).child(folded)),
        )
        .child(heading)
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(height(size) % 4.0, 0.0);
            assert!(height(size) >= 44.0);
        }
    }
}
