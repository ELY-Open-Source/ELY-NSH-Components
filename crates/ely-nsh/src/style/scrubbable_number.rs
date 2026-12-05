//! ScrubbableNumber: a segment readout dragged left or right to change its value, resting on detents.

use nsh_base::theme;
use nsh_core::{Cursor, canvas::LineCap, geometry::Axis, prelude::*};

use super::{
    adapt::touch_target,
    form_field::named,
    resolve,
    segment::Readout,
    tokens::{FONT_MONO, LINE, SPACE_SMALL, Size, focus_ring},
    typography::label,
};
use crate::headless::{drag::DragModel, motion::QUICK_MS, range::ValueRange};

/// The props of [`ScrubbableNumber`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ScrubbableNumberProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The value; the app owns it and hears `onChange`.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The lowest value.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The highest value.
    #[prop(default = 100.0)]
    pub max: Prop<f64>,
    /// The distance between detents.
    #[prop(default = 1.0)]
    pub step: Prop<f64>,
    /// A unit after the digits, in monospace.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// Small, default or large digits; the drag travel grows with them.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`ScrubbableNumber`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrubbableNumberEvent {
    /// A drag, key or assistive action settled on a new value.
    Change(f64),
}

/// Digit height and the drag travel, which is also the strip's width.
fn dims(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (16.0, 160.0),
        Size::Default => (24.0, 200.0),
        Size::Large => (32.0, 240.0),
    }
}

const STRIP: f32 = 8.0;

/// A hairline the width of the travel, ticks at the detents, and the accent up to the value: where a drag stands.
fn strip(model: DragModel, range: ValueRange, travel: f32) -> Painter {
    let t = theme();
    let y = STRIP / 2.0;
    let x = model.fraction(range, travel).mul(travel);
    let mut p = Painter::new()
        .line_cap(LineCap::Butt)
        .line_width(LINE)
        .stroke_color(resolve(t.border))
        .begin_path()
        .move_to(0.0, y)
        .line_to(travel, y)
        .stroke()
        .stroke_color(resolve(t.muted_foreground));
    for at in range.ticks() {
        p = p
            .begin_path()
            .move_to(at * travel, y - 3.0)
            .line_to(at * travel, y + 3.0)
            .stroke();
    }
    p.stroke_color(resolve(t.primary))
        .line_width(2.0)
        .begin_path()
        .move_to(0.0, y)
        .line_to(&x, y)
        .stroke()
}

/// The drag runs on the UI thread through the shared drag model; the readout draws the dragged value as it moves.
#[component]
pub fn ScrubbableNumber(
    props: ScrubbableNumberProps,
    cx: Scope<ScrubbableNumberEvent>,
) -> impl IntoElement {
    let spoken = named(props.label);
    let range = move || ValueRange::new(props.min.get(), props.max.get(), props.step.get());
    let travel = move || dims(props.size.get()).1;
    let model = DragModel::new(
        Axis::Horizontal,
        untracked(range),
        untracked(travel),
        props.value.get_untracked(),
    );
    let digit = move || dims(props.size.get()).0;
    let readout = canvas(move || {
        let range = range();
        let value = model
            .fraction(range, travel())
            .interpolate(&[0.0, 1.0], &[range.min() as f32, range.max() as f32]);
        Readout::of(range, digit()).draw(Painter::new(), &value, 0.0, 0.0, theme().foreground)
    })
    .w(move || px(Readout::of(range(), digit()).width()))
    .h(move || px(digit()));
    let unit = text(props.unit)
        .font_family(FONT_MONO.family)
        .text_size(px(12.0))
        .text_color(move || theme().muted_foreground);
    let face = view()
        .flex_col()
        .gap(px(8.0))
        .p(px(4.0))
        .rounded(px(4.0))
        .cursor(Cursor::ColResize)
        .transition_colors()
        .duration(QUICK_MS)
        .focus(focus_ring)
        .child(
            view()
                .flex_row()
                .items_end()
                .gap(px(8.0))
                .child(readout)
                .child(unit),
        )
        .child(
            canvas(move || strip(model, range(), travel()))
                .w(move || px(travel()))
                .h(px(STRIP)),
        );
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .child(label(props.label))
        .child(model.bind(
            touch_target(face),
            range,
            travel,
            spoken,
            move || props.value.get(),
            || false,
            move |value| cx.emit(ScrubbableNumberEvent::Change(value)),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_sit_on_the_grid() {
        for s in [Size::Small, Size::Default, Size::Large] {
            let (digit, travel) = dims(s);
            assert_eq!((digit % 4.0, travel % 4.0), (0.0, 0.0));
        }
    }
}
