//! ScrollArea: NSH's native scroll view filling its place, down or across; a named region that is a Tab stop while its content overflows.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::focus_inset;

/// The look of a [`ScrollArea`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScrollAreaVariant {
    /// It scrolls down.
    #[default]
    Vertical,
    /// It scrolls across.
    Horizontal,
}

/// The props of [`ScrollArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrollAreaProps {
    /// What screen readers call the region.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ScrollAreaVariant>,
    /// What scrolls.
    pub children: Prop<Children>,
}

/// The platform scrolls it on the UI thread with its own inertia and scroll bars; named and overflowing, it is a Tab stop where NSH gives views focus (macOS, the web, A20); the direction is fixed when it is built.
#[component]
pub fn ScrollArea(props: ScrollAreaProps) -> impl IntoElement {
    let across = props.variant.get_untracked() == ScrollAreaVariant::Horizontal;
    let viewport = signal(0.0_f32);
    let content = signal(0.0_f32);
    let extent = move |b: &Bounds<Points>| {
        if across {
            b.size.width.0
        } else {
            b.size.height.0
        }
    };
    let stop = move || !props.label.get().is_empty() && overflows(viewport.get(), content.get());
    let area = scroll()
        .flex_1()
        .min_h(px(0.0))
        .w_full()
        .role(AccessibilityRole::Region)
        .label(props.label)
        .focusable(stop)
        .on_layout(move |b: &Bounds<Points>| viewport.set(extent(b)))
        .focus(|s| focus_inset(s, theme().ring));
    let area = if across { area.horizontal() } else { area };
    let held = view()
        .on_layout(move |b: &Bounds<Points>| content.set(extent(b)))
        .child(props.children);
    let held = if across { held.flex_row() } else { held };
    area.child(held)
}

/// Whether the content runs past the viewport by at least a point.
fn overflows(viewport: f32, content: f32) -> bool {
    content - viewport >= 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_overflowing_content_makes_a_stop() {
        assert!(overflows(100.0, 240.0));
        assert!(!overflows(100.0, 100.5));
    }
}
