//! Oscilloscope: one period of the app's waveform swept across a graticule by a native phase loop.

use nsh_base::theme;
use nsh_core::{canvas::LineJoin, prelude::*};

use super::{
    resolve,
    tokens::{LEADING_LABEL, LINE, RADIUS, SPACE_SMALL, Size, TEXT_LABEL},
};
use crate::headless::oscilloscope::{self, Sweep};

const COLUMNS: u32 = 10;
const ROWS: u32 = 8;
const STEP_PT: f32 = 2.0;

/// The look of an [`Oscilloscope`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OscilloscopeVariant {
    #[default]
    Default,
}

/// The props of [`Oscilloscope`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct OscilloscopeProps {
    /// One period of the signal, each sample from -1 to 1.
    #[prop(default)]
    pub samples: Prop<Vec<f64>>,
    /// Periods the trace sweeps per second; 0 holds it still.
    #[prop(default = 1.0)]
    pub rate: Prop<f64>,
    /// Periods shown across the screen.
    #[prop(default = 2.0)]
    pub cycles: Prop<f64>,
    /// The uppercase label, also what screen readers say.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<OscilloscopeVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

#[derive(Debug, Clone, Copy)]
struct Dims {
    width: f32,
    height: f32,
}

impl Dims {
    fn of(size: Size) -> Self {
        match size {
            Size::Small => Dims {
                width: 192.0,
                height: 96.0,
            },
            Size::Default => Dims {
                width: 256.0,
                height: 128.0,
            },
            Size::Large => Dims {
                width: 384.0,
                height: 192.0,
            },
        }
    }
}

/// Lookup breakpoints of one closed period: sample k sits at k/n, and the first returns at 1.
fn period(samples: &[f32], center: f32, amplitude: f32) -> (Vec<f32>, Vec<f32>) {
    if samples.is_empty() {
        return (vec![0.0, 1.0], vec![center, center]);
    }
    let n = samples.len();
    let xs = (0..=n).map(|k| k as f32 / n as f32).collect();
    let ys = (0..=n)
        .map(|k| center - samples[k % n] * amplitude)
        .collect();
    (xs, ys)
}

fn graticule(mut p: Painter, d: Dims, faint: Hsla, axis: Hsla) -> Painter {
    let (cell_w, cell_h) = (d.width / COLUMNS as f32, d.height / ROWS as f32);
    p = p.line_width(LINE).stroke_color(faint);
    for i in 1..COLUMNS {
        let x = (i as f32 * cell_w).round() + 0.5;
        p = p.begin_path().move_to(x, 0.0).line_to(x, d.height).stroke();
    }
    for j in 1..ROWS {
        let y = (j as f32 * cell_h).round() + 0.5;
        p = p.begin_path().move_to(0.0, y).line_to(d.width, y).stroke();
    }
    let (mx, my) = (
        (d.width / 2.0).round() + 0.5,
        (d.height / 2.0).round() + 0.5,
    );
    p = p.stroke_color(axis);
    for k in 0..=(COLUMNS * 5) {
        let x = (k as f32 * cell_w / 5.0).round() + 0.5;
        p = p
            .begin_path()
            .move_to(x, my - 2.0)
            .line_to(x, my + 2.0)
            .stroke();
    }
    for k in 0..=(ROWS * 5) {
        let y = (k as f32 * cell_h / 5.0).round() + 0.5;
        p = p
            .begin_path()
            .move_to(mx - 2.0, y)
            .line_to(mx + 2.0, y)
            .stroke();
    }
    p
}

fn screen(phase: AnimatedValue, samples: &[f32], cycles: f32, d: Dims) -> Painter {
    let t = theme();
    let ink = resolve(t.foreground);
    let center = d.height / 2.0;
    let (xs, ys) = period(samples, center, center * 0.8);
    let points = (d.width / STEP_PT) as usize + 1;
    let mut p = graticule(Painter::new(), d, ink.opacity(0.08), ink.opacity(0.24))
        .stroke_color(resolve(t.primary))
        .line_width(1.5)
        .line_join(LineJoin::Round)
        .begin_path();
    for i in 0..points {
        let at = i as f32 / (points - 1) as f32;
        let y = phase.add(at * cycles).modulo(1.0).interpolate(&xs, &ys);
        p = if i == 0 {
            p.move_to(0.0, &y)
        } else {
            p.line_to(at * d.width, &y)
        };
    }
    p.stroke()
}

/// A scope screen: the app gives one period of a signal; the trace sweeps natively at `rate`.
#[component]
pub fn Oscilloscope(props: OscilloscopeProps) -> impl IntoElement {
    let sweep = Sweep::new(move || props.rate.get());
    let dims = move || Dims::of(props.size.get());
    view()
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
        .child(
            oscilloscope::bind(view(), props.label)
                .rounded(RADIUS)
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().muted)
                .overflow_hidden()
                .child(
                    canvas(move || {
                        let samples = oscilloscope::samples(&props.samples.get());
                        screen(
                            sweep.phase,
                            &samples,
                            oscilloscope::cycles(props.cycles.get()),
                            dims(),
                        )
                    })
                    .w(move || px(dims().width))
                    .h(move || px(dims().height)),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_closes_on_its_first_sample() {
        let (xs, ys) = period(&[0.0, 1.0, 0.0, -1.0], 50.0, 40.0);
        assert_eq!(xs, vec![0.0, 0.25, 0.5, 0.75, 1.0]);
        assert_eq!(ys, vec![50.0, 10.0, 50.0, 90.0, 50.0]);
    }

    #[test]
    fn no_samples_draw_a_flat_line() {
        assert_eq!(period(&[], 50.0, 40.0), (vec![0.0, 1.0], vec![50.0, 50.0]));
        assert_eq!(period(&[1.0], 50.0, 40.0).1, vec![10.0, 10.0]);
    }

    #[test]
    fn screens_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let d = Dims::of(size);
            assert_eq!((d.width % 4.0, d.height % 4.0), (0.0, 0.0));
        }
    }
}
