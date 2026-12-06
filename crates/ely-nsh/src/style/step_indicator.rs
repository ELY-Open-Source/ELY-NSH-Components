//! StepIndicator: numbered steps joined by hairlines, the current one in the accent; PageDots is its dot look.

use nsh_base::theme;
use nsh_core::{AccessibilityCurrent, AccessibilityState, prelude::*};

use super::{
    adapt::touch_target,
    tokens::{FONT_MONO, LINE, RADIUS, Size, WEIGHT_VALUE, focus_ring},
};
use crate::{alias, copy, headless::motion::QUICK_MS};

/// The look of a [`StepIndicator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StepIndicatorVariant {
    /// Numbered cells joined by hairlines; done steps filled, the current one in the accent.
    #[default]
    Default,
    /// Small dots; the current one widens in the accent (PageDots).
    Dots,
}

/// The props of [`StepIndicator`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepIndicatorProps {
    /// How many steps there are.
    #[prop(default = 1)]
    pub count: Prop<u32>,
    /// The current step, from 1.
    #[prop(default = 1)]
    pub current: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<StepIndicatorVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`StepIndicator`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepIndicatorEvent {
    /// A step was pressed: its number, from 1.
    #[args(step)]
    Select(u32),
}

/// Cell side and number size of each step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (20.0, 10.0),
        Size::Default => (24.0, 12.0),
        Size::Large => (32.0, 14.0),
    }
}

/// What screen readers say for step `n` of `total`.
pub(crate) fn step_label(dots: bool, n: u32, total: u32) -> String {
    let words = if dots {
        copy::NAV_PAGE_DOT
    } else {
        copy::NAV_STEP
    };
    words
        .replace("{n}", &n.to_string())
        .replace("{count}", &total.to_string())
}

/// Each step is a button that reports its number and says it is the current step or page.
#[component]
pub fn StepIndicator(props: StepIndicatorProps, cx: Scope<StepIndicatorEvent>) -> impl IntoElement {
    let dots = move || props.variant.get() == StepIndicatorVariant::Dots;
    let metric = move || metrics(props.size.get());
    let step = move |n: ReadSignal<u32>, _: ReadSignal<usize>| {
        let now = move || n.get() == props.current.get();
        let done = move || n.get() < props.current.get();
        let numeral = when(
            move || !dots(),
            move || {
                text(move || SharedString::from(n.get().to_string()))
                    .font_family(FONT_MONO.family)
                    .font_weight(WEIGHT_VALUE)
                    .text_size(move || px(metric().1))
                    .text_color(move || {
                        if now() {
                            theme().primary_foreground
                        } else if done() {
                            theme().background
                        } else {
                            theme().muted_foreground
                        }
                    })
            },
        );
        let cell = view()
            .flex_row()
            .items_center()
            .justify_center()
            .w(move || {
                let side = metric().0;
                match (dots(), now()) {
                    (true, true) => px(side),
                    (true, false) => px(side / 3.0),
                    _ => px(side),
                }
            })
            .h(move || px(if dots() { metric().0 / 3.0 } else { metric().0 }))
            .rounded(move || if dots() { px(metric().0 / 6.0) } else { RADIUS })
            .border(LINE)
            .border_color(move || {
                if now() {
                    theme().primary
                } else if done() || dots() {
                    theme().foreground
                } else {
                    theme().border
                }
            })
            .bg(move || {
                if now() {
                    theme().primary
                } else if done() {
                    theme().foreground
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_all()
            .duration(QUICK_MS)
            .child(numeral);
        let face = view()
            .role(AccessibilityRole::Button)
            .label(move || SharedString::from(step_label(dots(), n.get(), props.count.get())))
            .accessibility_state(move || AccessibilityState {
                current: now().then_some(if dots() {
                    AccessibilityCurrent::Page
                } else {
                    AccessibilityCurrent::Step
                }),
                ..AccessibilityState::default()
            })
            .on_press(move || cx.emit(StepIndicatorEvent::Select(n.get_untracked())))
            .flex_row()
            .items_center()
            .justify_center()
            .rounded(RADIUS)
            .focus(focus_ring)
            .child(cell);
        let joint = when(
            move || !dots() && n.get() < props.count.get(),
            move || {
                view()
                    .w(move || px(metric().0))
                    .min_w(px(4.0))
                    .flex_shrink(1.0)
                    .h(LINE)
                    .bg(move || {
                        if done() {
                            theme().foreground
                        } else {
                            theme().border
                        }
                    })
                    .accessibility_elements_hidden(true)
            },
        );
        view()
            .flex_row()
            .items_center()
            .flex_shrink(1.0)
            .min_w_0()
            .gap(move || px(if dots() { 0.0 } else { 8.0 }))
            .child(touch_target(face).flex_none())
            .child(joint)
    };
    view()
        .role(AccessibilityRole::Group)
        .flex_row()
        .items_center()
        .min_w_0()
        .style_when(dots, |s| s.flex_wrap().justify_center())
        .gap(move || px(if dots() { 4.0 } else { 8.0 }))
        .child(each(
            move || (1..=props.count.get()).collect::<Vec<u32>>(),
            |n| *n,
            step,
        ))
}

alias!(
    StepIndicator,
    StepIndicatorVariant::Dots,
    #[doc = "Page dots: one small dot per page, the current one widened in the accent."]
    PageDots
);
