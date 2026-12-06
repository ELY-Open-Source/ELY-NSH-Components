//! BoxPlot, with CandlestickChart and Histogram as its looks: per band a 1pt whisker from low to high over a box between two values.

use nsh_base::{
    plot::{
        AxisPlacement, BarBase, DotRadius, PlotAccessibilityValue, Scale, bar, dot, grid, plot,
        rule,
    },
    theme,
};
use nsh_core::{
    element::{RowAccessor, Rows},
    prelude::*,
};

use super::{
    chart::{
        BOTTOM_ROOM, TICKS, axis, empty, frame, hover_to, notice, plot_height, plot_motion, stage,
        value_axis, value_room,
    },
    line_chart::bands,
    tokens::{LINE, Size},
};
use crate::{
    alias, copy,
    headless::{
        chart::extent_with_zero,
        chart::{Layout, extent, nice, number},
        stats::{Bin, Quartiles, bins, quartiles},
    },
};

/// One group of a [`BoxPlot`]: its name and its raw values.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct BoxGroup {
    /// What the group is.
    pub name: SharedString,
    /// Its values; the plot finds the quartiles.
    pub values: Vec<f64>,
}

/// One period of a [`CandlestickChart`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct Candle {
    /// The period's name along the bottom.
    pub date: SharedString,
    /// The first value.
    pub open: f64,
    /// The highest value.
    pub high: f64,
    /// The lowest value.
    pub low: f64,
    /// The last value.
    pub close: f64,
}

/// The look of a [`BoxPlot`]: what it draws per band.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BoxPlotVariant {
    /// A box per group of `groups`: whiskers, the box with its median, outliers.
    #[default]
    Box,
    /// A candle per period of `candles`: the wick and a rising or falling body.
    Candles,
    /// A bar per bin of `values`, from zero to its count.
    Histogram,
}

/// The props of [`BoxPlot`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BoxPlotProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The groups of the box look, one box each, in order.
    #[prop(default)]
    pub groups: Prop<Vec<BoxGroup>>,
    /// The periods of the candle look, in order.
    #[prop(default)]
    pub candles: Prop<Vec<Candle>>,
    /// The raw values the histogram look counts.
    #[prop(default)]
    pub values: Prop<Vec<f64>>,
    /// How many equal bins the histogram look takes; 0 takes Sturges' rule.
    #[prop(default)]
    pub bins: Prop<u32>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<BoxPlotVariant>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`BoxPlot`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BoxPlotEvent {
    /// The pointer or the keys came to another band: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// How many outlier dots a box plot draws per band at most: the farthest from the median; its reading lists them all.
const OUTLIERS: usize = 8;

/// The outliers a band draws: all of them, or the [`OUTLIERS`] farthest from its median.
fn drawn(name: &str, q: &Quartiles) -> Vec<f64> {
    let mut o = q.outliers.clone();
    if o.len() > OUTLIERS {
        log::info!(
            "BoxPlot: {name} draws the {OUTLIERS} farthest of {} outliers",
            o.len()
        );
        o.sort_by(|a, b| (b - q.median).abs().total_cmp(&(a - q.median).abs()));
        o.truncate(OUTLIERS);
    }
    o
}

/// What the shared plot draws: `lo`..`hi` whiskers; boxes from `b0`, `up` tall in the accent or `down` tall in the foreground, one stack so both sit centered on the whisker; `m` the median and `o<i>` outliers.
#[derive(Clone, PartialEq)]
struct Ranges {
    names: Vec<SharedString>,
    rows: Rows,
    domain: [f64; 2],
    medians: bool,
    outliers: usize,
}

fn box_ranges(groups: &[BoxGroup], boxes: &[Quartiles]) -> Ranges {
    let n = groups.len();
    let col = |f: &dyn Fn(&Quartiles) -> f64| boxes.iter().map(f).collect::<Vec<_>>();
    let shown: Vec<Vec<f64>> = groups
        .iter()
        .zip(boxes)
        .map(|(g, q)| drawn(&g.name, q))
        .collect();
    let outliers = shown.iter().map(Vec::len).max().unwrap_or(0);
    let mut columns = vec![
        ("lo".into(), col(&|q| q.min)),
        ("hi".into(), col(&|q| q.max)),
        ("b0".into(), col(&|q| q.q1)),
        ("up".into(), col(&|q| q.q3 - q.q1)),
        ("down".into(), vec![f64::NAN; n]),
        ("m".into(), col(&|q| q.median)),
    ];
    columns.extend((0..outliers).map(|i| {
        let v = shown
            .iter()
            .map(|o| o.get(i).copied().unwrap_or(f64::NAN))
            .collect();
        (SharedString::from(format!("o{i}")), v)
    }));
    let all = boxes
        .iter()
        .flat_map(|q| [q.min, q.max].into_iter().chain(q.outliers.iter().copied()))
        .collect::<Vec<_>>();
    Ranges {
        names: groups.iter().map(|g| g.name.clone()).collect(),
        rows: Rows::from_columns(n, columns),
        domain: extent(&all),
        medians: true,
        outliers,
    }
}

fn candle_ranges(candles: &[Candle]) -> Ranges {
    let n = candles.len();
    let col = |f: &dyn Fn(&Candle) -> f64| candles.iter().map(f).collect::<Vec<_>>();
    let up = |c: &Candle| c.close >= c.open;
    let columns: Vec<(SharedString, Vec<f64>)> = vec![
        ("lo".into(), col(&|c| c.low)),
        ("hi".into(), col(&|c| c.high)),
        ("b0".into(), col(&|c| c.open.min(c.close))),
        (
            "up".into(),
            col(&|c| if up(c) { c.close - c.open } else { f64::NAN }),
        ),
        (
            "down".into(),
            col(&|c| if up(c) { f64::NAN } else { c.open - c.close }),
        ),
    ];
    let all = candles
        .iter()
        .flat_map(|c| [c.low, c.high])
        .collect::<Vec<_>>();
    Ranges {
        names: candles.iter().map(|c| c.date.clone()).collect(),
        rows: Rows::from_columns(n, columns),
        domain: extent(&all),
        medians: false,
        outliers: 0,
    }
}

fn bin_ranges(b: &[Bin]) -> Ranges {
    let n = b.len();
    let none = vec![f64::NAN; n];
    let counts: Vec<f64> = b.iter().map(|b| b.count as f64).collect();
    Ranges {
        names: b.iter().map(|b| number(b.from).into()).collect(),
        domain: extent_with_zero(&counts),
        rows: Rows::from_columns(
            n,
            [
                ("lo".into(), none.clone()),
                ("hi".into(), none.clone()),
                ("b0".into(), vec![0.0; n]),
                ("up".into(), counts),
                ("down".into(), none),
            ],
        ),
        medians: false,
        outliers: 0,
    }
}

/// Candles whose high and low do not hold their open and close, or with a number a chart cannot draw.
pub fn bad_candles(candles: &[Candle]) -> usize {
    candles
        .iter()
        .filter(|c| {
            let v = [c.open, c.high, c.low, c.close];
            crate::headless::chart::invalid(&v).is_some()
                || c.low > c.open.min(c.close)
                || c.high < c.open.max(c.close)
        })
        .count()
}

/// A box's whisker, its box (a 2pt gap in the box for the median), and its outlier rings.
fn marks(medians: bool, outliers: usize) -> Vec<AnyElement> {
    let box_bar = |tall: &str, ink: fn() -> AdaptiveColor| {
        bar()
            .base(BarBase::Row(RowAccessor::key("b0")))
            .value(RowAccessor::key(tall.to_string()))
            .stack(Some(SharedString::from("body")))
            .fill_color(ink)
            .into_element()
    };
    let mut out = vec![
        rule()
            .base(BarBase::Row(RowAccessor::key("lo")))
            .value(RowAccessor::key("hi"))
            .stroke_color(move || theme().foreground)
            .stroke_width(LINE)
            .into_element(),
        box_bar("up", || theme().primary),
    ];
    if medians {
        out.push(
            dot()
                .value(RowAccessor::key("m"))
                .r(DotRadius::Points(px(3.0)))
                .fill_color(move || theme().primary_foreground)
                .into_element(),
        );
    } else {
        out.push(box_bar("down", || theme().foreground));
    }
    out.extend((0..outliers).map(|i| {
        dot()
            .value(RowAccessor::key(format!("o{i}")))
            .r(DotRadius::Points(px(3.0)))
            .fill_color(move || theme().background)
            .stroke_color(move || theme().foreground)
            .stroke_width(LINE)
            .into_element()
    }));
    out
}

/// The shared plot: bands along the bottom named by `ranges`, a mono value axis, the readout from `spoken`.
fn range_chart(
    label: Prop<SharedString>,
    size: Prop<Size>,
    ranges: Memo<Result<Ranges, SharedString>>,
    spoken: impl Fn(usize) -> SharedString + Clone + 'static,
    on_hover: impl Fn(Option<u32>) + Clone + 'static,
) -> View {
    let hovered = signal(None::<u32>);
    let readout = std::rc::Rc::new(move || -> SharedString {
        match hovered.get() {
            Some(i) if ranges.with(|r| r.as_ref().is_ok_and(|r| (i as usize) < r.names.len())) => {
                spoken(i as usize)
            }
            _ => SharedString::default(),
        }
    });
    let read = move |r: &std::rc::Rc<dyn Fn() -> SharedString>| {
        let r = r.clone();
        move || r()
    };
    let readout: std::rc::Rc<dyn Fn() -> SharedString> = readout;
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        on_hover(index);
    };
    let count = move || ranges.with(|r| r.as_ref().map_or(0, |r| r.names.len()));
    let scale = computed(move || {
        nice(
            ranges.with(|r| r.as_ref().map_or([0.0, 1.0], |r| r.domain)),
            TICKS,
        )
    });
    // The marks follow the shape (an error, nothing, or how many outlier rows); values move in place.
    let shape = computed(move || {
        ranges.with(|r| match r {
            Err(e) => Err(e.clone()),
            Ok(r) if r.names.is_empty() => Ok(None),
            Ok(r) => Ok(Some((r.medians, r.outliers))),
        })
    });
    let shown = read(&readout);
    let chart = move || -> AnyElement {
        let (medians, outliers) = match shape.get() {
            Err(e) => return notice(e).into_element(),
            Ok(None) => return empty().into_element(),
            Ok(Some(s)) => s,
        };
        let marks = marks(medians, outliers);
        let spoken_now = read(&readout);
        let names = Prop::bind(move || {
            ranges.with(|r| r.as_ref().map(|r| r.names.clone()).unwrap_or_default())
        });
        let plot = plot()
            .data(move || {
                ranges.with(|r| {
                    r.as_ref().map_or_else(
                        |_| Rows::from_columns(0, Vec::<(SharedString, Vec<f64>)>::new()),
                        |r| r.rows.clone(),
                    )
                })
            })
            .x_scale(Scale::Band(bands()))
            .y_scale(move || Scale::Linear {
                domain: Some(scale.with(|s| s.0)),
                reverse: false,
            })
            .w_full()
            .h(move || plot_height(size.get()))
            .motion(plot_motion())
            .accessibility_label(move || Some(label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(spoken_now()),
                ..Default::default()
            })
            .on_hover_change(hover_to(pick_one.clone()))
            .child(
                grid()
                    .stroke_color(move || theme().border)
                    .stroke_width(LINE),
            )
            .children(marks)
            .child(axis(AxisPlacement::Bottom, Some(names)))
            .child(value_axis(scale));
        stage(
            plot,
            hovered,
            move || (value_room(scale), BOTTOM_ROOM),
            move || Layout::Bands(count()),
            read(&readout),
            pick_one.clone(),
        )
        .into_element()
    };
    frame(label, shown, dynamic(chart))
}

/// The spoken box of group `name`.
fn spoken_box(name: &str, q: &Quartiles) -> String {
    let mut out = copy::BOXPLOT_BOX
        .replace("{name}", name)
        .replace("{min}", &number(q.min))
        .replace("{max}", &number(q.max))
        .replace("{median}", &number(q.median))
        .replace("{q1}", &number(q.q1))
        .replace("{q3}", &number(q.q3));
    for v in &q.outliers {
        out.push_str(". ");
        out.push_str(
            &copy::BOXPLOT_OUTLIER
                .replace("{name}", name)
                .replace("{value}", &number(*v)),
        );
    }
    out
}

/// The box look's bands, or why its groups cannot be drawn.
fn box_chart(groups: &[BoxGroup]) -> Result<Ranges, SharedString> {
    if let Some(why) = crate::headless::chart::invalid(groups.iter().flat_map(|g| g.values.iter()))
    {
        log::error!("BoxPlot: {why}");
        return Err(why.into());
    }
    let boxes: Vec<Option<Quartiles>> = groups.iter().map(|g| quartiles(&g.values)).collect();
    let bad = boxes.iter().filter(|q| q.is_none()).count();
    if bad > 0 {
        log::error!("BoxPlot: {bad} groups have no values");
        return Err(copy::CHART_NOT_NUMBER
            .replace("{n}", &bad.to_string())
            .into());
    }
    Ok(box_ranges(
        groups,
        &boxes.into_iter().flatten().collect::<Vec<_>>(),
    ))
}

/// The candle look's bands, or why its candles cannot be drawn.
fn candle_chart(candles: &[Candle]) -> Result<Ranges, SharedString> {
    match bad_candles(candles) {
        0 => Ok(candle_ranges(candles)),
        n => {
            log::error!("BoxPlot: {n} candles break high >= open, close >= low");
            Err(copy::CANDLE_INVALID.replace("{n}", &n.to_string()).into())
        }
    }
}

/// The histogram look's bands, or why its values cannot be counted.
fn bin_chart(values: &[f64], count: u32) -> Result<Ranges, SharedString> {
    bins(values, count).map(|b| bin_ranges(&b)).map_err(|why| {
        log::error!("BoxPlot: {why}");
        why.into()
    })
}

/// What screen readers and the readout give for candle `i`.
fn candle_text(candles: &[Candle], i: usize) -> String {
    candles.get(i).map_or_else(String::new, |c| {
        copy::CANDLE_POINT
            .replace("{date}", &c.date)
            .replace("{open}", &number(c.open))
            .replace("{high}", &number(c.high))
            .replace("{low}", &number(c.low))
            .replace("{close}", &number(c.close))
    })
}

/// What screen readers and the readout give for bin `b`.
fn bin_line(b: &Bin) -> String {
    copy::HISTOGRAM_BIN
        .replace("{from}", &number(b.from))
        .replace("{to}", &number(b.to))
        .replace("{count}", &b.count.to_string())
}

/// Bands of ranges over NSH's plot: a box per group (whiskers in the foreground, the box in the accent with the median as a dot, outliers as rings), a candle per period (a rising body in the accent, a falling one in the foreground), or a bar per bin; the keys and the pointer step through the bands.
#[component]
pub fn BoxPlot(props: BoxPlotProps, cx: Scope<BoxPlotEvent>) -> impl IntoElement {
    let look = props.variant.get_untracked();
    let ranges = computed(move || match look {
        BoxPlotVariant::Box => props.groups.with(|g| box_chart(g)),
        BoxPlotVariant::Candles => props.candles.with(|c| candle_chart(c)),
        BoxPlotVariant::Histogram => props.values.with(|v| bin_chart(v, props.bins.get())),
    });
    // Each band's reading, worked out once per change of the data, so a moving finger only looks one up.
    let texts = computed(move || -> Vec<SharedString> {
        match look {
            BoxPlotVariant::Box => props.groups.with(|g| {
                g.iter()
                    .map(|g| {
                        quartiles(&g.values)
                            .map(|q| spoken_box(&g.name, &q))
                            .unwrap_or_default()
                            .into()
                    })
                    .collect()
            }),
            BoxPlotVariant::Candles => props
                .candles
                .with(|c| (0..c.len()).map(|i| candle_text(c, i).into()).collect()),
            BoxPlotVariant::Histogram => props.values.with(|v| {
                bins(v, props.bins.get())
                    .map(|b| b.iter().map(|b| bin_line(b).into()).collect())
                    .unwrap_or_default()
            }),
        }
    });
    let spoken =
        move |i: usize| -> SharedString { texts.with(|t| t.get(i).cloned().unwrap_or_default()) };
    range_chart(props.label, props.size, ranges, spoken, move |i| {
        cx.emit(BoxPlotEvent::Hover(i))
    })
}

alias!(
    BoxPlot,
    BoxPlotVariant::Candles,
    #[doc = "A candle per period: the wick and a rising or falling body."]
    CandlestickChart
);
alias!(
    BoxPlot,
    BoxPlotVariant::Histogram,
    #[doc = "The values counted into equal bins, a bar per bin."]
    Histogram
);

#[cfg(test)]
mod tests {
    use super::*;

    fn c(open: f64, high: f64, low: f64, close: f64) -> Candle {
        Candle {
            date: "d".into(),
            open,
            high,
            low,
            close,
        }
    }

    #[test]
    fn a_candle_must_hold_its_open_and_close() {
        assert_eq!(
            bad_candles(&[c(2.0, 3.0, 1.0, 2.5), c(2.0, 2.0, 2.0, 2.0)]),
            0
        );
        assert_eq!(
            bad_candles(&[c(2.0, 1.5, 1.0, 1.2), c(2.0, 3.0, 2.5, 2.8)]),
            2
        );
        assert_eq!(bad_candles(&[c(f64::NAN, 3.0, 1.0, 2.0)]), 1);
    }

    #[test]
    fn a_rising_candle_fills_the_accent_body_and_a_falling_one_the_other() {
        let r = candle_ranges(&[c(1.0, 4.0, 0.0, 3.0), c(3.0, 4.0, 0.0, 1.0)]);
        assert_eq!(r.domain, [0.0, 4.0]);
        assert_eq!(r.names.len(), 2);
    }

    #[test]
    fn a_band_draws_its_farthest_outliers() {
        let mut v: Vec<f64> = (0..40).map(|i| 50.0 + i as f64 * 0.1).collect();
        v.extend((0..10).map(|i| 100.0 + i as f64));
        v.push(-500.0);
        let q = quartiles(&v).unwrap();
        let d = drawn("Kick", &q);
        assert_eq!(d.len(), OUTLIERS);
        assert!(d.contains(&-500.0) && d.contains(&109.0));
    }

    #[test]
    fn spoken_boxes_list_their_outliers() {
        let q = quartiles(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 100.0]).unwrap();
        let s = spoken_box("Kick", &q);
        assert!(s.starts_with("Kick: 1 to 8, median 5, Q1 3, Q3 7"), "{s}");
        assert!(s.ends_with("Kick outlier: 100"), "{s}");
    }
}
