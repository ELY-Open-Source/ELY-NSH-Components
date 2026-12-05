//! Breadcrumb: the path to the current page; each step above it goes back there.

use nsh_base::{LinkOpenWith, theme};
use nsh_core::prelude::*;

use super::{
    adapt::touch_target,
    tokens::{FONT_MONO, FONT_SANS, LABEL_TRACKING, Size, WEIGHT_LABEL, focus_ring},
};
use crate::{copy, headless::motion::QUICK_MS};

/// The props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// The path from the top; the last is the current page.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Small, default or large text.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbEvent {
    /// A step above the current page was pressed: its place in `items`.
    #[args(index)]
    Select(u32),
}

fn text_size(size: Size) -> f32 {
    match size {
        Size::Small => 10.0,
        Size::Default => 12.0,
        Size::Large => 14.0,
    }
}

/// NSH's links own presses, focus and the current-page state; the last step is the current page and reports nothing.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps, cx: Scope<BreadcrumbEvent>) -> impl IntoElement {
    let size = move || text_size(props.size.get());
    let count = move || props.items.with(Vec::len);
    let step = move |item: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let last = move || index.get() + 1 == count();
        let words = text(item)
            .font_family(FONT_SANS.family)
            .font_weight(WEIGHT_LABEL)
            .uppercase()
            .text_size(move || px(size()))
            .letter_spacing(move || px(size() * LABEL_TRACKING))
            .text_color(move || {
                if last() {
                    theme().foreground
                } else {
                    theme().muted_foreground
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .group_hover(|s| s.text_color(move || theme().foreground));
        let link = touch_target(nsh_base::link())
            .href(move || Some(SharedString::from(format!("#{}", index.get()))))
            .open_with(LinkOpenWith::App)
            .current(last)
            .accessibility_label(move || Some(item.get()))
            .group()
            .justify_center()
            .rounded(px(2.0))
            .focus(focus_ring)
            .on_open(move |_: &SharedString| {
                if !last() {
                    cx.emit(BreadcrumbEvent::Select(index.get_untracked() as u32));
                }
            })
            .child(words);
        let slash = when(
            move || !last(),
            move || {
                text("/")
                    .font_family(FONT_MONO.family)
                    .text_size(move || px(size()))
                    .text_color(move || theme().muted_foreground)
                    .accessibility_elements_hidden(true)
            },
        );
        view()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .child(link)
            .child(slash)
    };
    view()
        .role(AccessibilityRole::Navigation)
        .label(copy::NAV_BREADCRUMB)
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .child(each(move || props.items.get(), |item| item.clone(), step))
}
