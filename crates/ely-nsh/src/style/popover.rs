//! Popover: content anchored to a trigger; HoverCard opens on a resting pointer or focus, Callout and Coachmark mark their target with the accent.

use std::time::Duration;

use nsh_base::{OpenChangeReason, PopoverEvent as Placed, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_height,
    button::button,
    tokens::{
        FONT_SANS, LABEL_TRACKING, LINE, RADIUS, SPACE_SMALL, Size, TEXT_BODY, TEXT_LABEL,
        WEIGHT_BODY, WEIGHT_LABEL, focus_ring,
    },
};
use crate::{alias, copy, headless::motion::QUICK_MS};

/// How long the pointer rests on a hover card's trigger before it opens, and stays away before it closes.
const REST_MS: u64 = 300;

/// The look of a [`Popover`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PopoverVariant {
    /// A framed button; a press opens and closes it.
    #[default]
    Default,
    /// Underlined words; a resting pointer or keyboard focus opens it, a press toggles it on touch screens (HoverCard).
    Hover,
    /// A framed button; the open bubble is outlined in the accent (Callout).
    Callout,
    /// Open at first, outlined in the accent, closed by its Done button (Coachmark).
    Coachmark,
}

/// The props of [`Popover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PopoverProps {
    /// The trigger's words.
    #[prop(default)]
    pub trigger: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PopoverVariant>,
    /// The trigger's height: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What it shows.
    pub children: Prop<Children>,
}

/// The events of a [`Popover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PopoverEvent {
    /// It opened (true) or closed (false).
    OpenChange(bool),
}

fn height(size: Size) -> f32 {
    match size {
        Size::Small => 28.0,
        Size::Default => 36.0,
        Size::Large => 44.0,
    }
}

/// The popup's classes: a 1pt frame, the accent's for a callout or a coachmark.
fn popup_class(variant: PopoverVariant) -> &'static str {
    match variant {
        PopoverVariant::Callout | PopoverVariant::Coachmark => {
            "p-6 gap-3 max-w-80 border border-primary bg-popover rounded-lg transition-opacity duration-200"
        }
        _ => {
            "p-6 gap-3 max-w-80 border border-border bg-popover rounded-lg transition-opacity duration-200"
        }
    }
}

/// Whether a guided bubble (a coachmark, a tour step) takes NSH's request to close for `reason`: only Escape or Back, never a stray press.
pub(crate) fn guided_closes(reason: OpenChangeReason) -> bool {
    matches!(reason, OpenChangeReason::Cancel)
}

/// The trigger opens the content beside it; NSH places it, follows scrolling and closes it on Escape or a press outside.
#[component]
pub fn Popover(props: PopoverProps, cx: Scope<PopoverEvent>) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let hover = variant == PopoverVariant::Hover;
    let open = signal(variant == PopoverVariant::Coachmark);
    let set = move |now: bool| {
        if open.get_untracked() != now {
            open.set(now);
            cx.emit(PopoverEvent::OpenChange(now));
        }
    };
    let timer = stored(None::<Spawned<()>>);
    let owner = Owner::current();
    // Pointer and focus (on the trigger or in the card) each hold a hover card open; the rest timer decides from them when it fires.
    let (pointed, focused, inside) = (signal(false), signal(false), signal(false));
    let held = move || pointed.get_untracked() || focused.get_untracked() || inside.get_untracked();
    let later = move || {
        if let Some(t) = timer.with(|t| t.take()) {
            t.cancel();
        }
        let t = owner.run(|| set_timeout(Duration::from_millis(REST_MS), move || set(held())));
        timer.with(|slot| *slot = Some(t));
    };
    let stay = move || {
        if let Some(t) = timer.with(|t| t.take()) {
            t.cancel();
        }
    };
    let words = text(props.trigger)
        .font_family(FONT_SANS.family)
        .text_color(move || theme().foreground);
    let face = if hover {
        let root = element_ref();
        root.on_focus_in(move || {
            focused.set(true);
            stay();
            set(true)
        });
        root.on_focus_out(move || {
            focused.set(false);
            later()
        });
        view()
            .element_ref(&root)
            .focusable(true)
            .role(AccessibilityRole::Button)
            .label(props.trigger)
            .flex_row()
            .items_center()
            .rounded(RADIUS)
            .focus(focus_ring)
            .h(move || px(touch_height(height(props.size.get()))))
            .min_w(px(touch_height(0.0)))
            .justify_center()
            .on_mouse_enter(move |_: &MouseEvent| {
                pointed.set(true);
                later()
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                pointed.set(false);
                later()
            })
            // A finger has no rest: a press toggles the card off desktop.
            .on_press(move || {
                if !is_desktop() {
                    set(!open.get_untracked())
                }
            })
            .child(
                words
                    .font_weight(WEIGHT_BODY)
                    .text_size(TEXT_BODY)
                    .underline(),
            )
            .into_element()
    } else {
        nsh_base::button()
            .accessibility_label(move || Some(props.trigger.get()))
            .flex_row()
            .items_center()
            .rounded(RADIUS)
            .transition_colors()
            .duration(QUICK_MS)
            .focus(focus_ring)
            .h(move || px(touch_height(height(props.size.get()))))
            .min_w(px(touch_height(0.0)))
            .px(px(16.0))
            .border(LINE)
            .border_color(move || {
                if open.get() && variant != PopoverVariant::Default {
                    theme().primary
                } else {
                    theme().border
                }
            })
            .bg(move || theme().background)
            .hover(|s| s.border_color(move || theme().muted_foreground))
            .child(
                words
                    .uppercase()
                    .font_weight(WEIGHT_LABEL)
                    .text_size(TEXT_LABEL)
                    .letter_spacing(px(TEXT_LABEL.0 * LABEL_TRACKING)),
            )
            .into_element()
    };
    let done = when(
        move || variant == PopoverVariant::Coachmark,
        move || {
            view().flex_row().justify_end().child(
                button()
                    .label(SharedString::from(copy::TOUR_DONE))
                    .size(Size::Small)
                    .on_press(move || set(false)),
            )
        },
    );
    let content = view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(props.children)
        .child(done);
    let content = if hover {
        let card = element_ref();
        card.on_focus_in(move || {
            inside.set(true);
            stay()
        });
        card.on_focus_out(move || {
            inside.set(false);
            later()
        });
        content
            .element_ref(&card)
            .on_mouse_enter(move |_: &MouseEvent| {
                pointed.set(true);
                stay()
            })
            .on_mouse_leave(move |_: &MouseEvent| {
                pointed.set(false);
                later()
            })
    } else {
        content
    };
    nsh_base::popover()
        .open(move || Some(open.get()))
        .on_open_change(move |e: &Placed| {
            if let Placed::OpenChange(now, reason) = e {
                if !*now && variant == PopoverVariant::Coachmark && !guided_closes(*reason) {
                    return;
                }
                stay();
                set(*now);
            }
        })
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(8.0))
        .popup_class(Some(SharedString::from(popup_class(variant))))
        .popup_starting_class(Some(SharedString::from("opacity-0")))
        .popup_ending_class(Some(SharedString::from("opacity-0 duration-160")))
        .trigger(face)
        .child(content)
}

alias!(
    Popover,
    PopoverVariant::Hover,
    #[doc = "A card about its trigger, shown while the pointer rests on it or focus reaches it."]
    HoverCard
);
alias!(
    Popover,
    PopoverVariant::Callout,
    #[doc = "A bubble outlined in the accent beside the control it explains."]
    Callout
);
alias!(
    Popover,
    PopoverVariant::Coachmark,
    #[doc = "A first-run bubble on a control, open until its Done button or Escape closes it."]
    Coachmark
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guided_bubbles_close_only_on_escape_or_back() {
        use OpenChangeReason::*;
        for (reason, closes) in [
            (Cancel, true),
            (TriggerPress, false),
            (PressOutside, false),
            (BackdropPress, false),
            (Swipe, false),
            (Select, false),
            (Hover, false),
        ] {
            assert_eq!(guided_closes(reason), closes, "{reason:?}");
        }
    }
}
