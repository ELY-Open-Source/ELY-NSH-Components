//! FormWizard: a form in steps; the step row and the current step's title above, Back and Next or Finish below.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    stack::space,
    step_indicator::step_indicator,
    tokens::{SPACE_SMALL, Size},
    typography::title,
};
use crate::copy;

/// The props of [`FormWizard`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FormWizardProps {
    /// The steps' titles, in order.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// The step shown, from 1.
    #[prop(default = 1)]
    pub current: Prop<u32>,
    /// The size of the steps and buttons, and the gap between the parts.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No step or button takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The step's work is in flight: Next or Finish shows it is working.
    #[prop(default)]
    pub busy: Prop<bool>,
    /// The current step's fields.
    pub children: Prop<Children>,
}

/// The events of a [`FormWizard`]; the app moves `current`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FormWizardEvent {
    /// Next was pressed on a step before the last.
    Next,
    /// Back was pressed.
    Back,
    /// Finish was pressed on the last step.
    Finish,
    /// A finished step in the step row was pressed: its number, from 1.
    #[args(step)]
    Select(u32),
}

/// The current step's index into `steps`, kept inside them.
fn index(current: u32, count: usize) -> usize {
    (current.max(1) as usize - 1).min(count.saturating_sub(1))
}

/// Steps before the current one can be revisited from the step row; the ones after cannot be skipped to.
#[component]
pub fn FormWizard(props: FormWizardProps, cx: Scope<FormWizardEvent>) -> impl IntoElement {
    let count = move || props.steps.with(Vec::len);
    let last = move || props.current.get() as usize >= count();
    let gap = move || space(props.size.get());
    let heading = move || {
        props
            .steps
            .with(|s| s.get(index(props.current.get(), s.len())).cloned())
            .unwrap_or_default()
    };
    let actions = view()
        .flex_row()
        .items_center()
        .justify_end()
        .gap(SPACE_SMALL)
        .child(when(
            move || props.current.get() > 1,
            move || {
                button()
                    .label(SharedString::from(copy::NAV_BACK))
                    .variant(ButtonVariant::Ghost)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_press(move || cx.emit(FormWizardEvent::Back))
            },
        ))
        .child(
            button()
                .label(move || {
                    SharedString::from(if last() {
                        copy::WIZARD_FINISH
                    } else {
                        copy::WIZARD_NEXT
                    })
                })
                .variant(ButtonVariant::Primary)
                .size(props.size)
                .disabled(props.disabled)
                .busy(props.busy)
                .on_press(move || {
                    if props.busy.get_untracked() {
                        return;
                    }
                    cx.emit(if last() {
                        FormWizardEvent::Finish
                    } else {
                        FormWizardEvent::Next
                    })
                }),
        );
    view()
        .flex_col()
        .gap(gap)
        .role(AccessibilityRole::Group)
        .label(heading)
        .child(
            step_indicator()
                .count(move || count() as u32)
                .current(props.current)
                .size(props.size)
                .on_select(move |step: &u32| {
                    if *step < props.current.get_untracked() && !props.disabled.get_untracked() {
                        cx.emit(FormWizardEvent::Select(*step));
                    }
                }),
        )
        .child(title(heading).role(AccessibilityRole::Header))
        .child(props.children)
        .child(actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_current_step_stays_inside_the_steps() {
        assert_eq!(index(0, 3), 0);
        assert_eq!(index(2, 3), 1);
        assert_eq!(index(9, 3), 2);
        assert_eq!(index(1, 0), 0);
    }
}
