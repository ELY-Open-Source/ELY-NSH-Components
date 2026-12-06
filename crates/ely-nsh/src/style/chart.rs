//! What every chart shares: series inks, the frame with its name and the readout of the row under the pointer, axis labels in mono, and the plot's motion.

use nsh_base::{
    plot::{AxisLabelStyle, AxisPlacement, PlotAxisElement, PlotMotion, TickFormat, plot_axis},
    theme,
};
use std::rc::Rc;

use nsh_core::{
    element::{Style, StyleRefinement, Timing, is_desktop},
    prelude::*,
};

use super::{
    tokens::{FONT_MONO, LINE, SPACE_SMALL, Size, TEXT_LABEL, WEIGHT_VALUE},
    typography::{body, label, value},
};
use crate::{
    copy,
    headless::{
        chart::{Layout, Picker, clip, label_room, tick},
        motion,
    },
};

/// The room under a plot for its bottom labels: one 10pt line and a 6pt gap, on the 4pt grid.
pub const BOTTOM_ROOM: f32 = 20.0;

/// One named run of values, one per category.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ChartSeries {
    /// What the values are.
    pub name: SharedString,
    /// One value per category, in the categories' order.
    pub values: Vec<f64>,
}

/// The ink of series `i`: the accent, then the foreground, then the muted foreground, around again.
pub fn ink(i: usize) -> AdaptiveColor {
    match i % 3 {
        0 => theme().primary,
        1 => theme().foreground,
        _ => theme().muted_foreground,
    }
}

/// How tall the plot is per size step.
pub fn plot_height(size: Size) -> Points {
    match size {
        Size::Small => px(160.0),
        Size::Default => px(240.0),
        Size::Large => px(320.0),
    }
}

/// The plot's motion: marks draw in over 200 ms, move to new values over 160 ms, the hover fades in 120 ms; NSH lands all of it at once under reduced motion.
pub fn plot_motion() -> PlotMotion {
    PlotMotion {
        pointer: None,
        enter: Some(Timing::new(motion::QUICK_MS, motion::ease_out())),
        exit: Some(Timing::new(motion::QUICK_MS, motion::ease_in())),
        appear: Some(Timing::new(motion::ENTER_MS, motion::ease_out())),
        update: Some(Timing::new(motion::SETTLE_MS, motion::ease_out())),
    }
}

/// Axis labels: small mono in the muted foreground.
pub fn axis_text(s: StyleRefinement) -> StyleRefinement {
    s.font_family(FONT_MONO.family)
        .text_size(TEXT_LABEL)
        .font_weight(WEIGHT_VALUE)
        .text_color(move || theme().muted_foreground)
}

/// An axis along `placement`, its labels in mono, its edge a 1pt border line; `names` gives each tick's words (categories, bands), else the numbers print grouped.
pub fn axis(placement: AxisPlacement, names: Option<Prop<Vec<SharedString>>>) -> PlotAxisElement {
    plot_axis()
        .placement(placement)
        .label_style(AxisLabelStyle::from(Style::from(axis_text(
            StyleRefinement::default(),
        ))))
        .line_style(|s| s.bg(move || theme().border).w(LINE).h(LINE))
        .format(move || {
            Some(match names {
                Some(names) => {
                    let names = names.get();
                    TickFormat::from_fn(move |v, _| {
                        names
                            .get(v.round() as usize)
                            .map(|n| clip(n).into())
                            .unwrap_or_default()
                    })
                }
                None => TickFormat::from_fn(|v, _| crate::headless::chart::tick(v).into()),
            })
        })
}

/// About how many ticks a value axis takes.
pub const TICKS: usize = 5;

/// A value scale: its nice domain and the ticks the y axis prints.
pub type Ticks = ([f64; 2], Vec<f64>);

/// The y axis of `scale`, its labels at the library's own ticks.
pub fn value_axis(scale: Memo<Ticks>) -> PlotAxisElement {
    axis(AxisPlacement::Left, None).tick_values(move || Some(scale.with(|s| s.1.clone())))
}

/// The room left of a plot for the labels of `scale`'s ticks.
pub fn value_room(scale: Memo<Ticks>) -> f32 {
    scale.with(|s| label_room(s.1.iter().map(|v| tick(*v))))
}

/// The plot with room for its labels: `room` gives the points on the left for the y labels and under it for the bottom ones. On touch screens a tap, or a finger moving sideways, picks what `layout` places under it, and `on_pick` takes it when it differs from `hovered`; a vertical move is left to the scroll view around. When the rows shrink under the one in `hovered`, `on_pick` hears none. On the web, the readout is announced while the keys or a finger lead.
pub fn stage(
    plot: impl IntoElement,
    hovered: Signal<Option<u32>>,
    room: impl Fn() -> (f32, f32) + 'static,
    layout: impl Fn() -> Layout + 'static,
    readout: impl Fn() -> SharedString + 'static,
    on_pick: impl Fn(Option<u32>) + 'static,
) -> View {
    let me = element_ref();
    let room = computed(room);
    let leading = signal(false);
    let readout = Rc::new(readout);
    let said = readout.clone();
    effect(move || {
        let text = readout();
        if cfg!(target_arch = "wasm32") && leading.get_untracked() && !text.is_empty() {
            announce_for_accessibility(text.to_string());
        }
    });
    me.on_focus_in(move || leading.set(true));
    me.on_focus_out(move || leading.set(false));
    let size = signal((0.0_f32, 0.0_f32));
    // Laid out once per change of the rows or the size, so a moving finger only looks up.
    let picker = computed(move || {
        let (left, under) = room.get();
        let (w, h) = size.get();
        Picker::new(&layout(), w - left, h - under)
    });
    let on_pick = Rc::new(on_pick);
    let gone = on_pick.clone();
    effect(move || {
        let shown = picker.with(|p| hovered.get_untracked().is_none_or(|i| p.shows(i as usize)));
        if !shown {
            gone(None);
        }
    });
    // An emptied or failed chart drops the stage; its hover goes with it.
    let dropped = on_pick.clone();
    cleanup(move || {
        if hovered.get_untracked().is_some() {
            dropped(None);
        }
    });
    let at = move |x: f32, y: f32| {
        let left = room.get_untracked().0;
        let index = picker.with_untracked(|p| p.pick(x - left, y));
        if hovered.get_untracked() != index {
            on_pick(index);
        }
    };
    let at = Rc::new(at);
    let (follow, held) = (at.clone(), at.clone());
    // A tap leads only for itself: it says its reading once on the web; a held finger leads until it lifts.
    let tap = move |x: f32, y: f32| {
        at(x, y);
        let text = said();
        if cfg!(target_arch = "wasm32") && !text.is_empty() {
            announce_for_accessibility(text.to_string());
        }
    };
    // Where the stage sits on the surface, measured once per gesture; moves before the measure lands wait for it.
    let origin = signal(None::<Point<Points>>);
    let waiting = signal(None::<Point<Points>>);
    let lift = move |_: &ResponderEvent| {
        origin.set(None);
        waiting.set(None);
        leading.set(false);
    };
    let stage = view()
        .w_full()
        .pl(move || px(room.get().0))
        .pb(move || px(room.get().1))
        .element_ref(&me)
        .on_layout(move |b: &Bounds<Points>| size.set((b.size.width.0, b.size.height.0)));
    // A press makes a view a key stop on desktops, where the plot itself is the stop.
    let stage = if is_desktop() {
        stage
    } else {
        stage
            .focusable(false)
            .on_press(move |e: &PressEvent| tap(e.position.x.0, e.position.y.0))
    };
    stage
        .claim_touches(
            TouchClaim::on_pan(PanActivation::horizontal(px(10.0), px(10.0))).ask(
                |request: &ClaimRequest| {
                    if !is_desktop() {
                        request.claim();
                    }
                },
            ),
        )
        .on_responder_grant(move |e: &ResponderEvent| {
            leading.set(true);
            let follow = follow.clone();
            waiting.set(Some(e.page));
            spawn(async move {
                let Some(m) = me.measure().await else {
                    log::error!(target: "ely_nsh::chart", "a pan on a chart that is not laid out");
                    return;
                };
                origin.set(Some(m.page));
                if let Some(page) = waiting.get_untracked() {
                    follow(page.x.0 - m.page.x.0, page.y.0 - m.page.y.0);
                }
            });
        })
        .on_responder_move(move |e: &ResponderEvent| match origin.get_untracked() {
            Some(o) => held(e.page.x.0 - o.x.0, e.page.y.0 - o.y.0),
            None => waiting.set(Some(e.page)),
        })
        .on_responder_release(lift)
        .on_responder_terminate(lift)
        .child(plot)
}

/// What the plot's own hover reports to `on_pick`: everything on desktops; on touch screens only rows, so a lifted finger leaves its readout.
pub fn hover_to(on_pick: impl Fn(Option<u32>) + 'static) -> impl Fn(&Option<u32>) + 'static {
    move |index: &Option<u32>| {
        if is_desktop() || index.is_some() {
            on_pick(*index);
        }
    }
}

/// The chart's name with the readout of the row under the pointer on its right (its line kept when empty, so nothing shifts), then `body`.
pub fn frame(
    name: Prop<SharedString>,
    readout: impl Fn() -> SharedString + 'static,
    body: impl IntoElement,
) -> View {
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .w_full()
        .child(
            view()
                .flex_row()
                .justify_between()
                .items_baseline()
                .gap(SPACE_SMALL)
                .min_h(px(16.0))
                .accessibility_elements_hidden(true)
                .child(label(name))
                .child(
                    value(readout)
                        .text_size(TEXT_LABEL)
                        .number_of_lines(1u32)
                        .text_color(move || theme().foreground),
                ),
        )
        .child(body)
}

/// What shows in place of a chart: why it cannot be drawn (logged as an error), or that it has no data.
pub fn notice(text: impl IntoReactive<SharedString>) -> Text {
    body(text)
        .role(AccessibilityRole::Text)
        .text_color(move || theme().foreground)
}

/// The empty chart's words.
pub fn empty() -> Text {
    notice(SharedString::from(copy::CHART_EMPTY))
}
