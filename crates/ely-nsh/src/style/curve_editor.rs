//! CurveEditor: a square plot of breakpoints joined by straight segments; each point drags on the UI thread.

use nsh_base::theme;
use nsh_core::{element::TransformKind, prelude::*};

use super::{
    adapt::TOUCH_TARGET,
    resolve,
    tokens::{LINE, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::{
    copy,
    headless::{curve, keys::bind_while},
};

/// One breakpoint of a [`CurveEditor`], as fractions: x 0 at the left, y 0 at the bottom.
#[derive(Debug, Clone, Copy, Default, PartialEq, JsObject)]
pub struct CurvePoint {
    /// 0 to 1, rising from point to point; the first is 0, the last 1.
    pub x: f32,
    /// 0 to 1.
    pub y: f32,
}

/// The props of [`CurveEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CurveEditorProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The breakpoints; the app owns them and hears `onChange`.
    #[prop(default)]
    pub value: Prop<Vec<CurvePoint>>,
    /// Small, default or large: the plot's side.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No editing; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`CurveEditor`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CurveEditorEvent {
    /// A point settled: the whole curve.
    Change(Vec<CurvePoint>),
}

/// The plot's side per step.
fn side(size: Size) -> f32 {
    match size {
        Size::Small => 160.0,
        Size::Default => 240.0,
        Size::Large => 320.0,
    }
}

/// With the plot focused: PageUp and PageDown pick a point; arrows move it 1%, with Shift 10%.
#[derive(Clone, Copy)]
enum Nudge {
    Pick(i32),
    Move(f32, f32),
}

const NUDGES: [(&str, Nudge); 10] = [
    ("pageup", Nudge::Pick(-1)),
    ("pagedown", Nudge::Pick(1)),
    ("left", Nudge::Move(-0.01, 0.0)),
    ("right", Nudge::Move(0.01, 0.0)),
    ("up", Nudge::Move(0.0, 0.01)),
    ("down", Nudge::Move(0.0, -0.01)),
    ("shift+left", Nudge::Move(-0.1, 0.0)),
    ("shift+right", Nudge::Move(0.1, 0.0)),
    ("shift+up", Nudge::Move(0.0, 0.1)),
    ("shift+down", Nudge::Move(0.0, -0.1)),
];

/// `x 0.25, y 0.50` in the writer's words.
fn spoken(p: (f32, f32)) -> String {
    copy::CURVE_POINT
        .replace("{x}", &format!("{:.2}", p.0))
        .replace("{y}", &format!("{:.2}", p.1))
}

/// The plot re-records when a point settles; between settles only bound transforms and canvas nodes move.
#[component]
pub fn CurveEditor(props: CurveEditorProps, cx: Scope<CurveEditorEvent>) -> impl IntoElement {
    let points = computed(move || {
        props
            .value
            .get()
            .iter()
            .map(|p| (p.x, p.y))
            .collect::<Vec<_>>()
    });
    let bad = computed(move || curve::invalid(&points.get()));
    effect(move || {
        if let Some(why) = bad.get() {
            log::error!(target: "ely_nsh::curve", "the curve is not drawn: {why}");
        }
    });
    let picked = signal(1usize);
    let focused = signal(false);
    let emit = move |next: Vec<(f32, f32)>| {
        cx.emit(CurveEditorEvent::Change(
            next.into_iter().map(|(x, y)| CurvePoint { x, y }).collect(),
        ))
    };
    bind_while(
        move || focused.get() && !props.disabled.get() && bad.get().is_none(),
        &NUDGES,
        move |n| {
            let p = points.get_untracked();
            let i = picked.get_untracked().min(p.len() - 1);
            match n {
                Nudge::Pick(d) => {
                    picked.set((i as i32 + d).rem_euclid(p.len() as i32) as usize);
                }
                Nudge::Move(dx, dy) => emit(curve::moved(&p, i, p[i].0 + dx, p[i].1 + dy)),
            }
        },
    );
    let stage = dynamic(move || {
        let s = side(props.size.get());
        let p = points.get();
        if bad.get().is_some() {
            return view().into_element();
        }
        let xs: Vec<f32> = p.iter().map(|q| q.0).collect();
        let nodes: Vec<_> = p
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                let (vx, vy) = (animated_value(x * s), animated_value((1.0 - y) * s));
                let (lo, hi) = curve::x_range(&xs, i);
                let cx_ =
                    vx.interpolate(&[lo * s, (hi * s).max(lo * s + 0.001)], &[lo * s, hi * s]);
                let cy_ = vy.interpolate(&[0.0, s], &[0.0, s]);
                (vx, vy, cx_, cy_)
            })
            .collect();
        let line = {
            let ends: Vec<_> = nodes.iter().map(|n| (n.2, n.3)).collect();
            canvas(move || {
                let t = theme();
                let mut paint = Painter::new()
                    .line_width(LINE)
                    .stroke_color(resolve(t.border));
                for k in 1..4 {
                    let at = s * k as f32 / 4.0;
                    paint = paint
                        .begin_path()
                        .move_to(at, 0.0)
                        .line_to(at, s)
                        .move_to(0.0, at)
                        .line_to(s, at)
                        .stroke();
                }
                let mut path = paint
                    .begin_path()
                    .line_width(2.0)
                    .stroke_color(resolve(t.primary))
                    .move_to(&ends[0].0, &ends[0].1);
                for (x, y) in &ends[1..] {
                    path = path.line_to(x, y);
                }
                path.stroke()
            })
            .absolute()
            .inset_0()
            .accessibility_elements_hidden(true)
            .pointer_events(PointerEvents::None)
        };
        let half = TOUCH_TARGET.0 / 2.0;
        let far = 1.0e5;
        let handles = nodes.iter().enumerate().map(|(i, (vx, vy, hx, hy))| {
            let tx = hx.interpolate(&[-far, far], &[-far - half, far - half]);
            let ty = hy.interpolate(&[-far, far], &[-far - half, far - half]);
            let lit = move || picked.get() == i;
            let start = p.clone();
            view()
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(TOUCH_TARGET)
                .h(TOUCH_TARGET)
                .items_center()
                .justify_center()
                .cursor(Cursor::Move)
                .bind_transform(TransformKind::TranslateX, &tx)
                .bind_transform(TransformKind::TranslateY, &ty)
                .pan_values(Some(vx), Some(vy))
                .on_pan_start(move |_: &PanEvent| picked.set(i))
                .on_pan_end(move |e: &PanEvent| match (e.value_x, e.value_y) {
                    (Some(x), Some(y)) => emit(curve::moved(&start, i, x / s, 1.0 - y / s)),
                    _ => log::error!(target: "ely_nsh::curve", "a drag ended without its bound values; the point stays"),
                })
                .child(
                    view()
                        .w(px(10.0))
                        .h(px(10.0))
                        .rounded(px(2.0))
                        .border(LINE)
                        .border_color(move || theme().background)
                        .bg(move || if lit() { theme().primary } else { theme().foreground }),
                )
        });
        view()
            .absolute()
            .inset_0()
            .child(line)
            .children(handles.collect::<Vec<_>>())
            .into_element()
    });
    let plot = view()
        .relative()
        .w(move || px(side(props.size.get())))
        .h(move || px(side(props.size.get())))
        .border(LINE)
        .border_color(move || theme().border)
        .focusable(true)
        .focus(focus_ring)
        .role(AccessibilityRole::Adjustable)
        .label(props.label)
        .accessibility_value(move || {
            let p = points.get();
            let i = picked.get().min(p.len().saturating_sub(1));
            Some(nsh_core::AccessibilityValue {
                min: None,
                max: None,
                now: None,
                text: p.get(i).map(|&q| spoken(q).into()),
            })
        })
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .pointer_events(move || {
            if props.disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .child(stage);
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(label(props.label))
        .child(plot)
        .child(when(
            move || bad.get().is_some(),
            move || label(copy::CURVE_INVALID).text_color(move || theme().foreground),
        ))
}
