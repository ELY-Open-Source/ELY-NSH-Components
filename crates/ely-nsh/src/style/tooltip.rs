//! Tooltip: the name of a control, shown after the pointer rests on it or focus reaches it.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::{TouchEvent, TouchPhase, element::is_desktop, prelude::*};

use super::tokens::{FONT_SANS, LEADING_CAPTION, RADIUS, TEXT_CAPTION, WEIGHT_VALUE};
use crate::headless::motion::QUICK_MS;

/// The props of [`Tooltip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TooltipProps {
    /// What it says.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The side of the control it shows on; the other side when that one has no room.
    #[prop(default = Placement::Top)]
    pub placement: Prop<Placement>,
    /// The control it names.
    pub children: Prop<Children>,
}

/// Rest before it shows.
pub const DELAY_MS: f64 = 500.0;

/// The tooltip owns when it shows: on desktops, the pointer resting [`DELAY_MS`] on its control or keyboard focus inside it; a press hides it until the pointer leaves. NSH's tooltip only presents it.
#[component]
pub fn Tooltip(props: TooltipProps) -> impl IntoElement {
    let desktop = is_desktop();
    let rested = signal(false);
    let focused = signal(false);
    let pressed = signal(false);
    let inside = signal(false);
    let rest = stored(None::<Spawned<()>>);
    let owner = Owner::current();
    let cancel = move || {
        if let Some(timer) = rest.with(|t| t.take()) {
            timer.cancel();
        }
    };
    let root = element_ref();
    root.on_focus_in(move || focused.set(true));
    root.on_focus_out(move || {
        focused.set(false);
        if !inside.get_untracked() {
            pressed.set(false);
        }
    });
    let shown = move || desktop && !pressed.get() && (rested.get() || focused.get());
    view()
        .element_ref(&root)
        .self_start()
        .on_mouse_enter(move |_: &MouseEvent| {
            inside.set(true);
            cancel();
            let timer = owner.run(|| {
                set_timeout(Duration::from_millis(DELAY_MS as u64), move || {
                    rested.set(true)
                })
            });
            rest.with(|t| *t = Some(timer));
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            cancel();
            inside.set(false);
            rested.set(false);
            pressed.set(false);
        })
        .on_touch(move |e: &TouchEvent| {
            if e.phase == TouchPhase::Start {
                cancel();
                pressed.set(true);
            }
        })
        .child(props.children)
        .tooltip(
            nsh_base::tooltip()
                .open(move || Some(shown()))
                .delay(f64::INFINITY)
                .placement(props.placement)
                .px(px(8.0))
                .py(px(4.0))
                .rounded(RADIUS)
                .bg(move || theme().foreground)
                .transition_opacity()
                .duration(QUICK_MS)
                .starting_class("opacity-0")
                .ending_class("opacity-0")
                .child(
                    text(props.text)
                        .font_family(FONT_SANS.family)
                        .font_weight(WEIGHT_VALUE)
                        .text_size(TEXT_CAPTION)
                        .line_height(LEADING_CAPTION)
                        .text_color(move || theme().background),
                ),
        )
}
