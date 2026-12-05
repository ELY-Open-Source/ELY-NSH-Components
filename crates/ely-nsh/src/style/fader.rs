//! Fader: a vertical slide control whose cap follows the finger 1:1, with a native segment readout.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    resolve,
    segment::Readout,
    tokens::{LEADING_LABEL, LINE, RADIUS_LARGE, SPACE_SMALL, Size, TEXT_LABEL},
};
use crate::headless::{drag::DragModel, range::ValueRange};

/// The look of a [`Fader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FaderVariant {
    #[default]
    Default,
}

/// The props of [`Fader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FaderProps {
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
    pub variant: Prop<FaderVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`Fader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FaderEvent {
    /// A drag, key or assistive action settled on a new value.
    #[args(value)]
    Change(f64),
}

#[derive(Debug, Clone, Copy)]
struct Dims {
    width: f32,
    travel: f32,
    cap_w: f32,
    cap_h: f32,
    digit: f32,
}

impl Dims {
    fn of(size: Size) -> Self {
        match size {
            Size::Small => Dims {
                width: 44.0,
                travel: 120.0,
                cap_w: 28.0,
                cap_h: 16.0,
                digit: 12.0,
            },
            Size::Default => Dims {
                width: 48.0,
                travel: 160.0,
                cap_w: 36.0,
                cap_h: 20.0,
                digit: 16.0,
            },
            Size::Large => Dims {
                width: 56.0,
                travel: 240.0,
                cap_w: 44.0,
                cap_h: 24.0,
                digit: 24.0,
            },
        }
    }

    fn height(&self) -> f32 {
        self.travel + self.cap_h
    }
}

fn slide(model: DragModel, range: ValueRange, d: Dims) -> Painter {
    let t = theme();
    let (cx, top) = (d.width / 2.0, d.cap_h / 2.0);
    let bottom = top + d.travel;
    let fraction = model.fraction(range, d.travel);
    let y = fraction.interpolate(&[0.0, 1.0], &[bottom, top]);
    let (cap_top, cap_bottom) = (y.sub(d.cap_h / 2.0), y.add(d.cap_h / 2.0));
    let (left, right) = (cx - d.cap_w / 2.0, cx + d.cap_w / 2.0);
    let ink = model
        .held
        .interpolate_colors(&[0.0, 1.0], &[resolve(t.foreground), resolve(t.primary)]);
    let mut p = Painter::new()
        .line_width(LINE)
        .stroke_color(resolve(t.muted_foreground));
    for at in range.ticks() {
        let ty = bottom - at * d.travel;
        let long = at == 0.0 || at == 0.5 || at == 1.0;
        p = p
            .begin_path()
            .move_to(0.0, ty)
            .line_to(if long { 6.0 } else { 3.0 }, ty)
            .stroke();
    }
    p.stroke_color(resolve(t.border))
        .begin_path()
        .move_to(cx, top)
        .line_to(cx, bottom)
        .stroke()
        .fill_color(resolve(t.primary))
        .fill_rect(cx - 1.0, &y, 2.0, &fraction.mul(d.travel))
        .fill_color(resolve(t.card))
        .stroke_color(resolve(t.border))
        .begin_path()
        .move_to(left, &cap_top)
        .line_to(right, &cap_top)
        .line_to(right, &cap_bottom)
        .line_to(left, &cap_bottom)
        .close_path()
        .fill()
        .stroke()
        .stroke_style(&ink)
        .line_width(2.0)
        .begin_path()
        .move_to(left + 4.0, &y)
        .line_to(right - 4.0, &y)
        .stroke()
}

/// A vertical fader: drag the cap, or use the arrow keys; it rests on detents.
#[component]
pub fn Fader(props: FaderProps, cx: Scope<FaderEvent>) -> impl IntoElement {
    let range = move || ValueRange::new(props.min.get(), props.max.get(), props.step.get());
    let dims = move || Dims::of(props.size.get());
    let travel = move || dims().travel;
    let model = DragModel::new(
        untracked(range),
        untracked(travel),
        props.value.get_untracked(),
    );
    effect(move || {
        let (range, travel) = (range(), travel());
        let value = range.snap(props.value.get());
        let changed = value != model.current.get_untracked();
        model.go(range, travel, value, changed);
    });
    let face = view()
        .w(move || px(dims().width))
        .h(move || px(dims().height()))
        .rounded(RADIUS_LARGE)
        .border_1()
        .border_color(AdaptiveColor::TRANSPARENT)
        .focus(|s| s.border_color(move || theme().ring))
        .transition_colors()
        .duration(120.0)
        .child(
            canvas(move || slide(model, range(), dims()))
                .w(move || px(dims().width))
                .h(move || px(dims().height())),
        );
    view()
        .items_center()
        .gap(SPACE_SMALL)
        .p(SPACE_SMALL)
        .child(
            text(props.label)
                .uppercase()
                .text_size(TEXT_LABEL)
                .line_height(LEADING_LABEL)
                .letter_spacing(px(0.8))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().muted_foreground),
        )
        .child(model.bind(face, range, travel, props.label, move |value| {
            cx.emit(FaderEvent::Change(value))
        }))
        .child(
            canvas(move || {
                let (range, d) = (range(), dims());
                let value = model
                    .fraction(range, d.travel)
                    .interpolate(&[0.0, 1.0], &[range.min() as f32, range.max() as f32]);
                Readout::of(range, d.digit).draw(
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

    #[test]
    fn sizes_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let d = Dims::of(size);
            for length in [d.width, d.travel, d.cap_w, d.cap_h, d.digit, d.height()] {
                assert_eq!(length % 4.0, 0.0, "{length}");
            }
        }
    }

    #[test]
    fn every_size_gives_a_44pt_touch_target() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let d = Dims::of(size);
            assert!(d.width >= 44.0 && d.height() >= 44.0);
        }
    }
}
