//! StepsNav: the steps of a flow in order, an LED and a mono number on each; finished steps go back when pressed.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_height,
    tokens::{LINE, Size, focus_ring},
    typography::{label, value},
};
use crate::{copy, headless::motion::QUICK_MS};

/// Where a step stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Done,
    Current,
    Next,
}

/// Where step `at` stands with `current` the step under way.
pub fn standing(at: usize, current: usize) -> Standing {
    match at.cmp(&current) {
        std::cmp::Ordering::Less => Standing::Done,
        std::cmp::Ordering::Equal => Standing::Current,
        std::cmp::Ordering::Greater => Standing::Next,
    }
}

/// What screen readers say for step `at` of `total`.
pub fn spoken(at: usize, total: usize, name: &str, current: usize) -> String {
    let state = match standing(at, current) {
        Standing::Done => copy::STEPS_DONE,
        Standing::Current => copy::STEPS_CURRENT,
        Standing::Next => copy::STEPS_NEXT,
    };
    format!(
        "{}, {state}",
        copy::STEPS_STEP
            .replace("{n}", &(at + 1).to_string())
            .replace("{total}", &total.to_string())
            .replace("{name}", name)
    )
}

/// The props of [`StepsNav`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepsNavProps {
    /// What screen readers call the steps.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The steps' names, in order.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The step under way, from 0.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`StepsNav`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepsNavEvent {
    /// A finished step was pressed: its index, for the app to go back to.
    Select(u32),
}

/// Steps in a row on desktops, a column on phones; a hairline joins neighbours on desktops.
#[component]
pub fn StepsNav(props: StepsNavProps, cx: Scope<StepsNavEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let current = move || props.current.get() as usize;
    let total = move || props.steps.with(|s| s.len());
    let step = move |name: ReadSignal<SharedString>, at: ReadSignal<usize>| {
        let stand = move || standing(at.get(), current());
        let done = move || stand() == Standing::Done;
        let led = view()
            .size(px(8.0))
            .rounded(px(4.0))
            .border(LINE)
            .border_color(move || {
                if stand() == Standing::Next {
                    theme().muted_foreground
                } else {
                    theme().primary
                }
            })
            .bg(move || {
                if stand() == Standing::Next {
                    theme().background
                } else {
                    theme().primary
                }
            })
            .transition_colors()
            .duration(QUICK_MS);
        let face = view()
            .role(AccessibilityRole::Button)
            .label(move || SharedString::from(spoken(at.get(), total(), &name.get(), current())))
            .focusable(done)
            .accessibility_state(move || AccessibilityState {
                disabled: !done(),
                selected: stand() == Standing::Current,
                ..Default::default()
            })
            .disabled(move || !done())
            .on_press(move || {
                if done() {
                    cx.emit(StepsNavEvent::Select(at.get_untracked() as u32));
                }
            })
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .min_h(px(touch_height(32.0)))
            .px(px(8.0))
            .rounded(px(2.0))
            .hover(move |s| {
                if done() {
                    s.bg(move || theme().muted)
                } else {
                    s
                }
            })
            .focus(focus_ring)
            .child(led)
            .child(
                value(move || SharedString::from(format!("{:02}", at.get() + 1))).text_color(
                    move || {
                        if stand() == Standing::Next {
                            theme().muted_foreground
                        } else {
                            theme().foreground
                        }
                    },
                ),
            )
            .child(label(name));
        let joint = when(
            move || desktop && at.get() + 1 < total(),
            move || {
                view()
                    .flex_1()
                    .min_w(px(24.0))
                    .h(LINE)
                    .bg(move || theme().border)
                    .accessibility_elements_hidden(true)
            },
        );
        view()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .when(desktop, |v| v.flex_1())
            .child(face)
            .child(joint)
    };
    view()
        .role(AccessibilityRole::Group)
        .label(props.label)
        .gap(px(8.0))
        .when(desktop, |v| v.flex_row().items_center())
        .child(each(move || props.steps.get(), |s| s.clone(), step))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stand_by_the_current_one() {
        assert_eq!(standing(0, 2), Standing::Done);
        assert_eq!(standing(2, 2), Standing::Current);
        assert_eq!(standing(3, 2), Standing::Next);
    }

    #[test]
    fn a_step_says_its_place_name_and_state() {
        let said = spoken(0, 4, "Record", 1);
        assert!(said.contains('1') && said.contains('4') && said.contains("Record"));
        assert!(said.ends_with(copy::STEPS_DONE));
    }
}
