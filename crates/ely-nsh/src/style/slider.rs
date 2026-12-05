//! Slider: a value on a hairline track with a rectangular cap, dragged on the UI thread; VerticalSlider and RangeSlider are its aliases.

use nsh_base::{SliderValue, theme};
use nsh_core::{element::CanvasArg, geometry::Axis, prelude::*};

use super::{
    adapt::touch_height,
    form_field::named,
    resolve,
    segment::Readout,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::headless::{drag::DragModel, range::ValueRange};
use crate::{alias, copy};

/// The look of a [`Slider`]: its axis and how many caps it has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SliderVariant {
    /// Horizontal, one cap.
    #[default]
    Default,
    /// Upright, one cap, the value under it (VerticalSlider).
    Vertical,
    /// Horizontal, two caps for `[start, end]` (RangeSlider).
    Range,
}

/// The props of [`Slider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SliderProps {
    /// The name, uppercased; also what screen readers call the caps.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// A number, or `[start, end]` with RangeSlider (a number there means the whole range); the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<SliderValue>,
    /// The lowest value.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The highest value.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// The distance between the detents it rests on.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// The look; fixed when it mounts.
    #[prop(default)]
    pub variant: Prop<SliderVariant>,
    /// Small, default or large cap and digits.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No dragging, keys or focus; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Slider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SliderEvent {
    /// A drag, key or assistive action settled on a new value; a range always comes sorted.
    Change(SliderValue),
}

/// The cap's travel along the track, the same at every size.
const TRAVEL: f32 = 200.0;

/// The cap across and along the track, and the digit height.
fn dims(size: Size) -> (f32, f32, f32) {
    match size {
        Size::Small => (16.0, 8.0, 12.0),
        Size::Default => (20.0, 12.0, 16.0),
        Size::Large => (24.0, 16.0, 24.0),
    }
}

/// The square each cap answers touches in: the cap and 4pt around it, at least the touch target off desktop.
fn hit(size: Size) -> f32 {
    touch_height(dims(size).0 + 8.0)
}

/// The value one cap shows: a number, the start of a range.
fn single(range: ValueRange, value: SliderValue) -> f64 {
    match value {
        SliderValue::Single(v) | SliderValue::Range(v, _) => range.snap(v),
    }
}

/// `[start, end]` held to the range, snapped and sorted; a number means the whole range.
fn pair(range: ValueRange, value: SliderValue) -> (f64, f64) {
    match value {
        SliderValue::Range(a, b) => {
            let (a, b) = (range.snap(a), range.snap(b));
            (a.min(b), a.max(b))
        }
        SliderValue::Single(_) => (range.min(), range.max()),
    }
}

/// The rail, the accent between its start (or the low cap) and the cap, and the caps, which take the accent while held.
fn track(caps: &[DragModel], range: ValueRange, size: Size, vertical: bool) -> Painter {
    let t = theme();
    let (across, along, _) = dims(size);
    let h = hit(size);
    let mid = h / 2.0;
    let at = |m: &DragModel| m.fraction(range, TRAVEL).mul(TRAVEL);
    let pos = |m: &DragModel| {
        if vertical {
            at(m).mul(-1.0).add(mid + TRAVEL)
        } else {
            at(m).add(mid)
        }
    };
    let mut p = Painter::new().fill_color(resolve(t.border));
    p = if vertical {
        p.fill_rect(mid - 1.0, mid, 2.0, TRAVEL)
    } else {
        p.fill_rect(mid, mid - 1.0, TRAVEL, 2.0)
    };
    p = p.fill_color(resolve(t.primary));
    p = match (caps, vertical) {
        ([one], true) => p.fill_rect(mid - 1.0, &pos(one), 2.0, &at(one)),
        ([one], false) => p.fill_rect(mid, mid - 1.0, &at(one), 2.0),
        ([lo, hi, ..], _) => p.fill_rect(&pos(lo), mid - 1.0, &at(hi).sub(&at(lo)), 2.0),
        ([], _) => p,
    };
    let (w, l) = if vertical {
        (across, along)
    } else {
        (along, across)
    };
    for m in caps {
        let c = pos(m);
        let ink = m
            .held
            .interpolate_colors(&[0.0, 1.0], &[resolve(t.foreground), resolve(t.primary)]);
        let (x0, x1, y0, y1): (CanvasArg, CanvasArg, CanvasArg, CanvasArg) = if vertical {
            (
                (mid - w / 2.0).into(),
                (mid + w / 2.0).into(),
                (&c.sub(l / 2.0)).into(),
                (&c.add(l / 2.0)).into(),
            )
        } else {
            (
                (&c.sub(w / 2.0)).into(),
                (&c.add(w / 2.0)).into(),
                (mid - l / 2.0).into(),
                (mid + l / 2.0).into(),
            )
        };
        p = p
            .fill_color(resolve(t.background))
            .stroke_style(&ink)
            .line_width(LINE)
            .begin_path()
            .move_to(x0.clone(), y0.clone())
            .line_to(x1.clone(), y0)
            .line_to(x1, y1.clone())
            .line_to(x0, y1)
            .close_path()
            .fill()
            .stroke();
    }
    p
}

/// A segment readout of one cap's dragged value.
fn readout(
    model: DragModel,
    range: impl Fn() -> ValueRange + Copy + 'static,
    size: impl Fn() -> Size + Copy + 'static,
) -> impl IntoElement {
    let digit = move || dims(size()).2;
    canvas(move || {
        let range = range();
        let value = model
            .fraction(range, TRAVEL)
            .interpolate(&[0.0, 1.0], &[range.min() as f32, range.max() as f32]);
        Readout::of(range, digit()).draw(Painter::new(), &value, 0.0, 0.0, theme().foreground)
    })
    .w(move || px(Readout::of(range(), digit()).width()))
    .h(move || px(digit()))
}

/// Each cap is its own drag target, moved by a transform bound to its drag on the UI thread; nothing lays out while it moves. A range's caps never cross, and their 44 pt targets meet at the caps' centers: Start's ends at its cap, End's begins at its.
#[component]
pub fn Slider(props: SliderProps, cx: Scope<SliderEvent>) -> impl IntoElement {
    let spoken = named(props.label);
    let variant = props.variant.get_untracked();
    let (vertical, ranged) = (
        variant == SliderVariant::Vertical,
        variant == SliderVariant::Range,
    );
    let axis = if vertical {
        Axis::Vertical
    } else {
        Axis::Horizontal
    };
    let range = move || ValueRange::new(props.min.get(), props.max.get(), props.step.get());
    let travel = || TRAVEL;
    let (start, end) = untracked(move || {
        let (r, v) = (range(), props.value.get());
        if ranged {
            pair(r, v)
        } else {
            (single(r, v), r.max())
        }
    });
    let lo = DragModel::new(axis, untracked(range), TRAVEL, start);
    let hi = DragModel::new(axis, untracked(range), TRAVEL, end);
    let wanted = move |end: bool| {
        let (r, v) = (range(), props.value.get());
        match (ranged, end) {
            (true, false) => pair(r, v).0,
            (true, true) => pair(r, v).1,
            (false, _) => single(r, v),
        }
    };
    let emit = move |moved: f64, end: bool| {
        cx.emit(SliderEvent::Change(match (ranged, end) {
            (true, false) => SliderValue::Range(moved.min(wanted(true)), wanted(true)),
            (true, true) => SliderValue::Range(wanted(false), moved.max(wanted(false))),
            (false, _) => SliderValue::Single(moved),
        }))
    };
    let named =
        move |part: &'static str| move || SharedString::from(format!("{}, {part}", spoken()));
    let side = move || hit(props.size.get());
    let cap = move |model: DragModel, name: Box<dyn Fn() -> SharedString>, end: bool| {
        let clamped = if vertical {
            model.drag.interpolate(&[-TRAVEL, 0.0], &[-TRAVEL, 0.0])
        } else {
            model.drag.interpolate(&[0.0, TRAVEL], &[0.0, TRAVEL])
        };
        let target = view()
            .absolute()
            .left(move || px(if ranged && end { side() } else { 0.0 }))
            .top(move || px(if vertical { TRAVEL } else { 0.0 }))
            .w(move || px(side()))
            .h(move || px(side()))
            .rounded(RADIUS)
            .focus(focus_ring);
        let target = if vertical {
            target.bind_translate_y(&clamped)
        } else {
            target.bind_translate_x(&clamped)
        };
        model.bind(
            target,
            range,
            travel,
            name,
            move || wanted(end),
            move || props.disabled.get(),
            move |v| emit(v, end),
        )
    };
    let caps: Vec<DragModel> = if ranged { vec![lo, hi] } else { vec![lo] };
    let drawn = caps.clone();
    let inset = move || if ranged { side() / 2.0 } else { 0.0 };
    let face = view()
        .relative()
        .w(move || {
            px(if vertical {
                side()
            } else {
                side() + TRAVEL + 2.0 * inset()
            })
        })
        .h(move || px(if vertical { side() + TRAVEL } else { side() }))
        .style_when(props.disabled, |s| {
            s.opacity(0.4).pointer_events(PointerEvents::None)
        })
        .child(
            canvas(move || track(&drawn, range(), props.size.get(), vertical))
                .absolute()
                .top(px(0.0))
                .bottom(px(0.0))
                .left(move || px(inset()))
                .right(move || px(inset())),
        )
        .children(if ranged {
            vec![
                cap(lo, Box::new(named(copy::SLIDER_START)), false),
                cap(hi, Box::new(named(copy::SLIDER_END)), true),
            ]
        } else {
            vec![cap(lo, Box::new(spoken), false)]
        });
    let size = move || props.size.get();
    let value = view()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(readout(lo, range, size))
        .children(ranged.then(|| {
            text("–")
                .font_family(FONT_MONO.family)
                .text_color(move || theme().muted_foreground)
        }))
        .children(ranged.then(|| readout(hi, range, size)));
    let head = view()
        .flex_row()
        .justify_between()
        .items_center()
        .gap(SPACE_SMALL)
        .child(label(props.label));
    if vertical {
        view()
            .flex_col()
            .items_center()
            .gap(SPACE_SMALL)
            .child(head)
            .child(face)
            .child(value)
            .into_element()
    } else {
        view()
            .flex_col()
            .gap(SPACE_SMALL)
            .self_start()
            .child(head.child(value))
            .child(face)
            .into_element()
    }
}

alias!(
    Slider,
    SliderVariant::Vertical,
    #[doc = "An upright slider."]
    VerticalSlider
);
alias!(
    Slider,
    SliderVariant::Range,
    #[doc = "A slider with two caps for `[start, end]`."]
    RangeSlider
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_comes_snapped_held_and_sorted_and_a_number_means_the_whole_range() {
        let r = ValueRange::new(0.0, 100.0, 10.0);
        assert_eq!(pair(r, SliderValue::Range(80.0, 20.0)), (20.0, 80.0));
        assert_eq!(pair(r, SliderValue::Range(-5.0, 140.0)), (0.0, 100.0));
        assert_eq!(pair(r, SliderValue::Range(33.0, 67.0)), (30.0, 70.0));
        assert_eq!(pair(r, SliderValue::Single(0.0)), (0.0, 100.0));
    }

    #[test]
    fn one_cap_takes_a_number_or_the_start_of_a_range() {
        let r = ValueRange::new(0.0, 10.0, 1.0);
        assert_eq!(single(r, SliderValue::Single(12.0)), 10.0);
        assert_eq!(single(r, SliderValue::Range(3.0, 8.0)), 3.0);
    }

    #[test]
    fn sizes_sit_on_the_grid_and_caps_meet_the_touch_target_off_desktop() {
        assert_eq!(TRAVEL % 4.0, 0.0);
        for s in [Size::Small, Size::Default, Size::Large] {
            let (across, along, digit) = dims(s);
            assert_eq!((across % 4.0, along % 4.0, digit % 4.0), (0.0, 0.0, 0.0));
            assert!(crate::style::adapt::touch_height_on(across + 8.0, false) >= 44.0);
        }
    }
}
