//! Tour: a row of controls and, while it runs, one accent-outlined bubble at a time beside the control its step explains.

use nsh_base::{PopoverEvent as Placed, theme};
use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    button::{ButtonVariant, button},
    popover::guided_closes,
    tokens::{
        FONT_SANS, LABEL_TRACKING, LINE, RADIUS, SPACE_SMALL, Size, TEXT_LABEL, WEIGHT_LABEL,
        focus_ring,
    },
    typography::{body, value},
};
use crate::{copy, headless::motion::QUICK_MS};

/// One step of a [`Tour`]: the control it points at and what it says.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TourStep {
    /// The control's words.
    pub target: SharedString,
    /// What the step says about it.
    pub body: SharedString,
}

/// The props of [`Tour`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TourProps {
    /// What screen readers call the row of controls.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The steps, in order.
    #[prop(default)]
    pub steps: Prop<Vec<TourStep>>,
    /// Running while true; the app owns it and hears `onClose`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The controls' height: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Tour`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TourEvent {
    /// Another step is shown, from 0.
    Step(u32),
    /// Skip, Done or Escape ended it.
    Close,
}

fn height(size: Size) -> f32 {
    match size {
        Size::Small => 28.0,
        Size::Default => 36.0,
        Size::Large => 44.0,
    }
}

/// The counter of step `at` (from 0) of `total`.
fn counter(at: usize, total: usize) -> String {
    copy::TOUR_STEP
        .replace("{n}", &(at + 1).to_string())
        .replace("{total}", &total.to_string())
}

/// Starts at the first step each time it opens; Back, Next and Done move through the steps; only Skip, Done or Escape end it.
#[component]
pub fn Tour(props: TourProps, cx: Scope<TourEvent>) -> impl IntoElement {
    let at = signal(0_usize);
    let total = move || props.steps.with(|s| s.len());
    let go = move |to: usize| {
        at.set(to);
        cx.emit(TourEvent::Step(to as u32));
    };
    let end = move || {
        if props.open.get_untracked() {
            cx.emit(TourEvent::Close);
        }
    };
    effect(move || {
        if props.open.get() {
            at.set(0);
        }
    });
    let stop = move |step: ReadSignal<TourStep>, i: ReadSignal<usize>| {
        let shown = move || props.open.get() && at.get() == i.get();
        let face = nsh_base::button()
            .accessibility_label(move || Some(step.get().target))
            .flex_row()
            .items_center()
            .h(move || px(touch_height(height(props.size.get()))))
            .min_w(px(touch_height(0.0)))
            .px(px(16.0))
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || {
                if shown() {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .bg(move || theme().background)
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.border_color(move || theme().muted_foreground))
            .focus(focus_ring)
            .child(
                text(move || step.get().target)
                    .font_family(FONT_SANS.family)
                    .font_weight(WEIGHT_LABEL)
                    .text_size(TEXT_LABEL)
                    .letter_spacing(px(TEXT_LABEL.0 * LABEL_TRACKING))
                    .uppercase()
                    .text_color(move || theme().foreground),
            );
        let last = move || i.get() + 1 >= total();
        let moves = view()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(
                value(move || SharedString::from(counter(i.get(), total())))
                    .mr(SPACE_SMALL)
                    .text_color(move || theme().muted_foreground),
            )
            .child(
                button()
                    .label(SharedString::from(copy::TOUR_SKIP))
                    .variant(ButtonVariant::Ghost)
                    .size(Size::Small)
                    .on_press(end),
            )
            .child(when(
                move || i.get() > 0,
                move || {
                    button()
                        .label(SharedString::from(copy::TOUR_BACK))
                        .size(Size::Small)
                        .on_press(move || go(i.get_untracked() - 1))
                },
            ))
            .child(
                button()
                    .label(move || {
                        SharedString::from(if last() {
                            copy::TOUR_DONE
                        } else {
                            copy::TOUR_NEXT
                        })
                    })
                    .variant(ButtonVariant::Primary)
                    .size(Size::Small)
                    .on_press(move || {
                        if last() {
                            end()
                        } else {
                            go(i.get_untracked() + 1)
                        }
                    }),
            );
        nsh_base::popover()
            .open(move || Some(shown()))
            .on_open_change(move |e: &Placed| match e {
                Placed::OpenChange(true, _) if props.open.get_untracked() => go(i.get_untracked()),
                Placed::OpenChange(false, reason) if guided_closes(*reason) => end(),
                _ => {}
            })
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(8.0))
            .popup_class(Some(SharedString::from(
                "p-6 gap-3 max-w-80 border border-primary bg-popover rounded-lg transition-opacity duration-200",
            )))
            .popup_starting_class(Some(SharedString::from("opacity-0")))
            .popup_ending_class(Some(SharedString::from("opacity-0 duration-160")))
            .trigger(face)
            .child(
                view()
                    .flex_col()
                    .gap(SPACE_SMALL)
                    .role(AccessibilityRole::Group)
                    .label(move || SharedString::from(counter(i.get(), total())))
                    .child(body(move || step.get().body).text_color(move || theme().foreground))
                    .child(moves),
            )
    };
    view()
        .flex_row()
        .flex_wrap()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(each(move || props.steps.get(), |s| s.target.clone(), stop))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_counter_counts_from_one() {
        assert_eq!(counter(0, 3), "1 of 3");
        assert_eq!(counter(2, 3), "3 of 3");
    }
}
