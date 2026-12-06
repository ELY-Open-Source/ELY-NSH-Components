//! SignaturePad: a hairline field the finger or pointer signs in; Clear shows by intent, and Delete clears from the keyboard. The Whiteboard look (WhiteboardCanvas) is taller, has no baseline and adds Undo.

use nsh_base::theme;
use nsh_core::{canvas::LineCap, prelude::*};

use super::{
    button::{ButtonVariant, button},
    icon_button::{IconButtonVariant, icon_button},
    resolve,
    tokens::{LINE, RADIUS, Size, focus_ring},
};
use crate::headless::{
    intent::{region, secondary},
    keys::bind_while,
};
use crate::{alias, copy};

const CLEAR_KEYS: [(&str, ()); 2] = [("backspace", ()), ("delete", ())];

/// The look of a [`SignaturePad`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SignaturePadVariant {
    /// A signing field with a baseline.
    #[default]
    Signature,
    /// A taller drawing area with Undo (WhiteboardCanvas).
    Whiteboard,
}

/// The props of [`SignaturePad`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SignaturePadProps {
    /// What screen readers say for the field; none says `signature.label`.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The field's height: 120, 160 or 200 pt; a whiteboard 320, 400 or 480 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// A signature or a whiteboard.
    #[prop(default)]
    pub variant: Prop<SignaturePadVariant>,
    /// It takes no strokes.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`SignaturePad`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SignaturePadEvent {
    /// A stroke ended or the field was cleared: the strokes, each its points as x then y in points.
    Change(Vec<Vec<f32>>),
}

fn height(size: Size, variant: SignaturePadVariant) -> f32 {
    let base = match size {
        Size::Small => 120.0,
        Size::Default => 160.0,
        Size::Large => 200.0,
    };
    match variant {
        SignaturePadVariant::Signature => base,
        SignaturePadVariant::Whiteboard => base + 200.0 + (base - 120.0),
    }
}

/// The strokes as flat x, y lists, as the event sends them.
fn flat(strokes: &[Vec<(f32, f32)>]) -> Vec<Vec<f32>> {
    strokes
        .iter()
        .map(|s| s.iter().flat_map(|p| [p.0, p.1]).collect())
        .collect()
}

/// Finished strokes draw once per stroke; a move re-records only the stroke being drawn, whose room for 256 points is kept from stroke to stroke.
#[component]
pub fn SignaturePad(props: SignaturePadProps, cx: Scope<SignaturePadEvent>) -> impl IntoElement {
    let strokes = signal(Vec::<Vec<(f32, f32)>>::new());
    let live = signal(Vec::<(f32, f32)>::new());
    let start = signal((0.0_f32, 0.0_f32));
    let drawing = signal(false);
    let focused = signal(false);
    let name = move || {
        let own = props.label.get();
        if own.is_empty() {
            SharedString::from(match props.variant.get() {
                SignaturePadVariant::Signature => copy::SIGNATURE_LABEL,
                SignaturePadVariant::Whiteboard => copy::BOARD_LABEL,
            })
        } else {
            own
        }
    };
    let clear = move || {
        if props.disabled.get_untracked() || strokes.with_untracked(Vec::is_empty) {
            return;
        }
        strokes.set(Vec::new());
        live.set(Vec::new());
        log::info!("signature cleared");
        cx.emit(SignaturePadEvent::Change(Vec::new()));
    };
    let undo = move || {
        if props.disabled.get_untracked() || strokes.with_untracked(Vec::is_empty) {
            return;
        }
        strokes.update(|s| {
            s.pop();
        });
        log::info!("board stroke undone");
        cx.emit(SignaturePadEvent::Change(
            strokes.with_untracked(|s| flat(s)),
        ));
    };
    let end = move || {
        if drawing.get_untracked() {
            drawing.set(false);
            let stroke = live.with_untracked(Clone::clone);
            live.update(Vec::clear);
            strokes.update(|s| s.push(stroke));
            cx.emit(SignaturePadEvent::Change(
                strokes.with_untracked(|s| flat(s)),
            ));
        }
    };
    bind_while(move || focused.get(), &CLEAR_KEYS, move |()| clear());
    let ink = move |paths: Box<dyn Fn() -> Painter>| canvas(paths).absolute().inset(px(0.0));
    let done = ink(Box::new(move || {
        let color = resolve(theme().foreground);
        strokes.with(|all| all.iter().fold(pen(color), |p, s| trace(p, s)).stroke())
    }));
    let current = ink(Box::new(move || {
        let color = resolve(theme().foreground);
        live.with(|s| trace(pen(color), s).stroke())
    }));
    let field = view()
        .relative()
        .w_full()
        .h(move || px(height(props.size.get(), props.variant.get())))
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().border)
        .bg(move || theme().background)
        .overflow_hidden()
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .role(AccessibilityRole::Image)
        .label(name)
        .focus(focus_ring)
        .on_press(|| {})
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .claim_touches(TouchClaim::on_start().ask(move |request: &ClaimRequest| {
            if !props.disabled.get_untracked() {
                request.claim();
            }
        }))
        .keep_touches(true)
        .on_responder_grant(move |e: &ResponderEvent| {
            let at = (e.location.x.0, e.location.y.0);
            start.set(at);
            drawing.set(true);
            live.update(|s| {
                s.clear();
                s.reserve(256);
                s.push(at);
            });
        })
        .on_responder_move(move |e: &ResponderEvent| {
            let (x, y) = start.get_untracked();
            let d = e.gesture.delta;
            live.update(|s| s.push((x + d.x.0, y + d.y.0)));
        })
        .on_responder_release(move |_: &ResponderEvent| end())
        .on_responder_terminate(move |_: &ResponderEvent| end())
        .child(done)
        .child(current)
        .child(when(
            move || props.variant.get() == SignaturePadVariant::Signature,
            || {
                view()
                    .absolute()
                    .left(px(16.0))
                    .right(px(16.0))
                    .bottom(px(32.0))
                    .h(LINE)
                    .bg(move || theme().border)
            },
        ));
    region(
        view().relative().w_full().child(field).child(
            view()
                .absolute()
                .top(px(4.0))
                .right(px(4.0))
                .flex_row()
                .gap(px(4.0))
                .child(when(
                    move || props.variant.get() == SignaturePadVariant::Whiteboard,
                    move || {
                        secondary(
                            button()
                                .variant(ButtonVariant::Ghost)
                                .label(SharedString::from(copy::BOARD_UNDO))
                                .size(Size::Small)
                                .disabled(move || {
                                    props.disabled.get() || strokes.with(Vec::is_empty)
                                })
                                .on_press(undo),
                            false,
                        )
                    },
                ))
                .child(secondary(
                    icon_button()
                        .variant(IconButtonVariant::Close)
                        .label(SharedString::from(copy::SIGNATURE_CLEAR))
                        .size(Size::Small)
                        .disabled(move || props.disabled.get() || strokes.with(Vec::is_empty))
                        .on_press(clear),
                    false,
                )),
        ),
    )
}

/// A 2pt round pen in `color`, its path begun.
fn pen(color: Hsla) -> Painter {
    Painter::new()
        .line_cap(LineCap::Round)
        .line_width(px(2.0))
        .stroke_color(color)
        .begin_path()
}

/// `stroke` added to the path; a single point draws a dot.
fn trace(p: Painter, stroke: &[(f32, f32)]) -> Painter {
    let Some(&(x, y)) = stroke.first() else {
        return p;
    };
    stroke
        .iter()
        .skip(1)
        .fold(p.move_to(x, y).line_to(x, y), |p, &(x, y)| p.line_to(x, y))
}

alias!(
    SignaturePad,
    SignaturePadVariant::Whiteboard,
    #[doc = "A drawing area for strokes by finger or pointer, with Undo and Clear."]
    WhiteboardCanvas
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strokes_send_flat_points() {
        assert_eq!(
            flat(&[vec![(1.0, 2.0), (3.0, 4.0)], vec![]]),
            vec![vec![1.0, 2.0, 3.0, 4.0], vec![]]
        );
        let sign = SignaturePadVariant::Signature;
        let board = SignaturePadVariant::Whiteboard;
        assert_eq!(
            [height(Size::Small, sign), height(Size::Large, sign)],
            [120.0, 200.0]
        );
        assert_eq!(
            [Size::Small, Size::Default, Size::Large].map(|s| height(s, board)),
            [320.0, 400.0, 480.0]
        );
    }
}
