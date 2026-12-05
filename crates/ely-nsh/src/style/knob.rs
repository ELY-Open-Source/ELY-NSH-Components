//! Knob: a rotary control drawn on a canvas, with a native seven-segment readout.

use std::f32::consts::{PI, TAU};

use nsh_base::theme;
use nsh_core::{canvas::LineCap, prelude::*};

use super::typography::label;
use super::{
    resolve,
    segment::Readout,
    tokens::{LINE, RADIUS_LARGE, SPACE_SMALL, Size},
};
use crate::headless::motion::QUICK_MS;
use crate::headless::{drag::DragModel, range::ValueRange};

const START: f32 = 0.75 * PI;
const SWEEP: f32 = 1.5 * PI;
const TRAVEL: f32 = 240.0;

/// The look of a [`Knob`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KnobVariant {
    #[default]
    Default,
}

/// The props of [`Knob`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KnobProps {
    /// The value; the app owns it and hears changes with `onChange`.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The lowest value.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The highest value.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// The distance between detents; 0 turns them off.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// The uppercase label, also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KnobVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Knob`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KnobEvent {
    /// A drag, key or assistive action settled on a new value.
    #[args(value)]
    Change(f64),
}

#[derive(Debug, Clone, Copy)]
struct Dims {
    body: f32,
    ring: f32,
    digit: f32,
}

impl Dims {
    fn of(size: Size) -> Self {
        match size {
            Size::Small => Dims {
                body: 40.0,
                ring: 12.0,
                digit: 12.0,
            },
            Size::Default => Dims {
                body: 56.0,
                ring: 16.0,
                digit: 16.0,
            },
            Size::Large => Dims {
                body: 88.0,
                ring: 20.0,
                digit: 24.0,
            },
        }
    }

    fn side(&self) -> f32 {
        self.body + 2.0 * self.ring
    }
}

fn dial(model: DragModel, range: ValueRange, dims: Dims) -> Painter {
    let t = theme();
    let side = dims.side();
    let (c, r) = (side / 2.0, dims.body / 2.0);
    let track = r + 4.0;
    let angle = model
        .fraction(range, TRAVEL)
        .interpolate(&[0.0, 1.0], &[START, START + SWEEP]);
    let mut p = Painter::new().line_cap(LineCap::Butt).line_width(LINE);
    for at in range.ticks() {
        let a = START + at * SWEEP;
        let end = at == 0.0 || at == 1.0;
        let inner = track + if end { 3.0 } else { 5.0 };
        let outer = r + dims.ring - 2.0;
        p = p
            .stroke_color(resolve(t.muted_foreground))
            .begin_path()
            .move_to(c + a.cos() * inner, c + a.sin() * inner)
            .line_to(c + a.cos() * outer, c + a.sin() * outer)
            .stroke();
    }
    let ink = model
        .held
        .interpolate_colors(&[0.0, 1.0], &[resolve(t.foreground), resolve(t.primary)]);
    p.stroke_color(resolve(t.border))
        .begin_path()
        .arc(c, c, track, START, START + SWEEP)
        .stroke()
        .fill_color(resolve(t.card))
        .begin_path()
        .arc(c, c, r, 0.0, TAU)
        .fill()
        .stroke()
        .stroke_color(resolve(t.primary))
        .line_width(2.0)
        .begin_path()
        .arc(c, c, track, START, &angle)
        .stroke()
        .save()
        .translate(c, c)
        .rotate(&angle)
        .stroke_style(&ink)
        .begin_path()
        .move_to(r * 0.35, 0.0)
        .line_to(r - 6.0, 0.0)
        .stroke()
        .restore()
}

/// A rotary control: drag up or down, or use the arrow keys; it rests on detents.
#[component]
pub fn Knob(props: KnobProps, cx: Scope<KnobEvent>) -> impl IntoElement {
    let range = move || ValueRange::new(props.min.get(), props.max.get(), props.step.get());
    let model = DragModel::new(untracked(range), TRAVEL, props.value.get_untracked());
    effect(move || {
        let range = range();
        let value = range.snap(props.value.get());
        let changed = value != model.current.get_untracked();
        model.go(range, TRAVEL, value, changed);
    });
    let dims = move || Dims::of(props.size.get());
    let face = view()
        .size(move || px(dims().side()))
        .rounded(RADIUS_LARGE)
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus(|s| s.border_color(move || theme().ring))
        .transition_colors()
        .duration(QUICK_MS)
        .child(canvas(move || dial(model, range(), dims())).size(move || px(dims().side())));
    view()
        .items_center()
        .gap(SPACE_SMALL)
        .p(SPACE_SMALL)
        .child(label(props.label))
        .child(model.bind(
            face,
            range,
            || TRAVEL,
            props.label,
            move |value| cx.emit(KnobEvent::Change(value)),
        ))
        .child(
            canvas(move || {
                let range = range();
                let value = model
                    .fraction(range, TRAVEL)
                    .interpolate(&[0.0, 1.0], &[range.min() as f32, range.max() as f32]);
                Readout::of(range, dims().digit).draw(
                    Painter::new(),
                    &value,
                    0.0,
                    0.0,
                    theme().foreground,
                )
            })
            .w(move || px(Readout::of(range(), dims().digit).width()))
            .h(move || px(dims().digit)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::adapt::{TOUCH_TARGET, meets_touch_target, touch_slop};

    #[test]
    fn sizes_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let d = Dims::of(size);
            assert_eq!(d.side() % 4.0, 0.0);
            assert_eq!(d.digit % 4.0, 0.0);
        }
    }

    #[test]
    fn every_size_meets_the_phone_touch_target() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let side = px(Dims::of(size).side());
            assert!(meets_touch_target(
                side,
                side,
                touch_slop(side, side, false)
            ));
            assert!(side.0 >= TOUCH_TARGET.0);
        }
    }
}
