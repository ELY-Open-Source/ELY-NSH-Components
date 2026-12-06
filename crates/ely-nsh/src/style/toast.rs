//! Toast: a short notice at the screen's edge that leaves after its time; its dismiss or Escape sends it sooner. Snackbar sits bottom center everywhere.

use std::time::Duration;

use nsh_base::{
    Anchor, SwipeDirection, ToastManager, ToastMotion, ToastOptions, ToastStackState,
    ToastTransitionStatus, theme, toast_stack,
};
use nsh_core::{
    element::{is_desktop, safe_area},
    prelude::*,
    time::now,
};

use super::{
    button::{ButtonVariant, button},
    icon_button::{IconButtonVariant, icon_button},
    tokens::{LINE, RADIUS, SPACE, SPACE_SMALL, Size},
    typography::body,
};
use crate::{
    alias, copy,
    headless::{
        intent::{region, secondary},
        motion::{ENTER_MS, SETTLE_MS},
    },
};

/// The look of a [`Toast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToastVariant {
    /// An unlit LED.
    #[default]
    Default,
    /// An LED lit in the accent.
    Accent,
    /// Bottom center on every screen (Snackbar).
    Snackbar,
}

/// The props of [`Toast`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToastProps {
    /// What it says.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Shown (controlled): each change to true shows the message anew; `Close` asks to set it false.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Milliseconds it stays before it leaves by itself, 1000 at least.
    #[prop(default = 4000)]
    pub duration: Prop<u32>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<ToastVariant>,
    /// The words of its one action, pressed before it leaves (`Undo`); empty shows none.
    #[prop(default)]
    pub action: Prop<SharedString>,
}

/// The events of a [`Toast`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToastEvent {
    /// Its time ran out, or it was dismissed: set `open` false.
    Close,
    /// Its action was pressed; it leaves as after a dismiss.
    Action,
}

/// How often the lifecycle advances while a toast is mounted.
const TICK_MS: u64 = 50;
const WIDTH: f32 = 360.0;

/// NSH's stack and manager, on the library's 200 ms enter and 160 ms exit.
fn motion() -> ToastMotion {
    let mut m = ToastMotion::sonner();
    m.duration = Duration::from_millis(ENTER_MS as u64);
    m.exit_duration = Duration::from_millis(SETTLE_MS as u64);
    m.collapsed_peek = px(8.0);
    m.expanded_gap = px(8.0);
    m
}

fn timeout(ms: u32) -> ToastOptions {
    ToastOptions::timeout(Some(Duration::from_millis(u64::from(ms.max(1000)))))
}

/// Bottom right on desktops (bottom center for a snackbar), bottom center across the width on phones; the lifecycle ticks only while a toast is mounted.
#[component]
pub fn Toast(props: ToastProps, cx: Scope<ToastEvent>) -> impl IntoElement {
    let manager = stored(ToastManager::<u64, SharedString>::new(motion()));
    let shown = signal(Vec::<(u64, SharedString, ToastTransitionStatus)>::new());
    let current = stored(0_u64);
    let ticker = stored(None::<Spawned<()>>);
    let state = ToastStackState::new();
    let sync = move || {
        shown.set(manager.with(|m| m.visible(3).map(|(id, t, s)| (*id, t.clone(), s)).collect()))
    };
    let close = move || cx.emit(ToastEvent::Close);
    let tick = move || {
        let id = current.with(|c| *c);
        let step = manager.with(|m| m.advance(now(), state.is_expanded()));
        if step.ending.contains(&id) {
            close();
        }
        if step.changed {
            sync();
        }
        if manager.with(|m| m.is_empty())
            && let Some(handle) = ticker.with(|t| t.take())
        {
            handle.cancel();
        }
    };
    // The ticker belongs to the component, not to the effect run that starts it: a rerun would cancel it.
    let owner = Owner::current();
    let start = move || {
        if ticker.with(|t| t.is_none()) {
            let handle = owner.run(|| set_interval(Duration::from_millis(TICK_MS), tick));
            ticker.with(|t| *t = Some(handle));
        }
    };
    let dismiss = move |id: u64| {
        let ended = manager.with(|m| m.dismiss(&id, now()));
        if ended && id == current.with(|c| *c) {
            close();
        }
        sync();
    };
    effect(move || {
        let open = props.open.get();
        untracked(move || {
            if open {
                let id = current.with(|c| {
                    *c += 1;
                    *c
                });
                let message = props.message.get();
                announce_for_accessibility(message.to_string());
                manager.with(|m| m.push(id, message, timeout(props.duration.get()), now()));
                sync();
                start();
            } else {
                manager.with(|m| m.dismiss(&current.with(|c| *c), now()));
                sync();
            }
        })
    });
    let lit = move || props.variant.get() == ToastVariant::Accent;
    let desktop = is_desktop();
    let corner = desktop && props.variant.get_untracked() != ToastVariant::Snackbar;
    let item = move |item: ReadSignal<(u64, SharedString, ToastTransitionStatus)>| {
        region(
            nsh_base::toast()
                .transition_status(move || item.get().2)
                .swipe_direction(None::<SwipeDirection>)
                .on_dismiss_request(move || dismiss(item.get_untracked().0))
                .flex_row()
                .items_center()
                .gap(SPACE_SMALL)
                .pl(px(16.0))
                .pr(px(4.0))
                .py(px(4.0))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .bg(move || theme().background)
                .transition_all()
                .duration(move || {
                    if item.get().2 == ToastTransitionStatus::Ending {
                        SETTLE_MS
                    } else {
                        ENTER_MS
                    }
                })
                .starting_class("opacity-0 translate-y-2")
                .ending_class("opacity-0")
                .child(
                    view()
                        .flex_none()
                        .w(px(8.0))
                        .h(px(8.0))
                        .rounded(RADIUS)
                        .border(LINE)
                        .border_color(move || theme().foreground)
                        .bg(move || {
                            if lit() {
                                theme().primary
                            } else {
                                theme().background
                            }
                        }),
                )
                .child(
                    body(move || {
                        let (id, words, _) = item.get();
                        if id == current.with(|c| *c) {
                            props.message.get()
                        } else {
                            words
                        }
                    })
                    .flex_1(),
                )
                .child(when(
                    move || !props.action.get().is_empty(),
                    move || {
                        button()
                            .label(props.action)
                            .variant(ButtonVariant::Ghost)
                            .size(Size::Small)
                            .on_press(move || {
                                let (id, _, status) = item.get_untracked();
                                if status != ToastTransitionStatus::Ending {
                                    cx.emit(ToastEvent::Action);
                                    dismiss(id)
                                }
                            })
                    },
                ))
                .child(secondary(
                    icon_button()
                        .variant(IconButtonVariant::Close)
                        .label(SharedString::from(copy::DISMISS))
                        .size(Size::Small)
                        .on_press(move || dismiss(item.get_untracked().0)),
                    !desktop,
                )),
        )
    };
    view().child(when(
        move || !shown.with(|v| v.is_empty()),
        move || {
            let stack = toast_stack()
                .motion(motion())
                .placement(if corner {
                    Anchor::BottomRight
                } else {
                    Anchor::BottomCenter
                })
                .state(state)
                .on_cancel(move || dismiss(current.with(|c| *c)))
                .child(each(shown, |(id, _, _)| *id, move |entry, _| item(entry)));
            let stack = if desktop {
                stack.w(px(WIDTH))
            } else {
                stack.w_full()
            };
            overlay()
                .left_0()
                .right_0()
                .bottom_0()
                .p(SPACE)
                .pb(move || px(safe_area().bottom.0 + SPACE.0))
                .when(corner, |o| o.items_end())
                .when(desktop && !corner, |o| o.items_center())
                .pointer_events(PointerEvents::BoxNone)
                .child(stack)
        },
    ))
}

alias!(
    Toast,
    ToastVariant::Snackbar,
    #[doc = "A short notice bottom center with one action, such as Undo."]
    Snackbar
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headless::motion::RANGE_MS;

    #[test]
    fn motion_stays_in_the_library_range_and_time_has_a_floor() {
        let m = motion();
        assert!(RANGE_MS.contains(&(m.duration.as_millis() as f32)));
        assert!(RANGE_MS.contains(&(m.exit_duration.as_millis() as f32)));
        assert_eq!(timeout(200).timeout, Some(Duration::from_millis(1000)));
    }
}
