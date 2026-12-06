//! SankeyChart: flows between named nodes as muted ribbons between 8pt accent nodes, names in mono beside them.

use nsh_base::{
    plot::{PlotAccessibilityValue, SankeyLinks, plot, sankey},
    theme,
};
use nsh_core::{
    element::{RowText, Rows, is_desktop},
    prelude::*,
};

use super::{
    chart::{empty, frame, hover_to, notice, plot_height, plot_motion},
    tokens::{FONT_MONO, Size, TEXT_LABEL, WEIGHT_VALUE},
};
use crate::{
    copy,
    headless::{chart::number, keys::bind_while},
};

/// One flow of a [`SankeyChart`]: from node `from` to node `to`, by their indices.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct SankeyFlow {
    /// The index of the node it leaves.
    pub from: u32,
    /// The index of the node it reaches.
    pub to: u32,
    /// Its size, above zero.
    pub value: f64,
}

/// The props of [`SankeyChart`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SankeyChartProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The nodes' names, in order.
    #[prop(default)]
    pub nodes: Prop<Vec<SharedString>>,
    /// The flows between them.
    #[prop(default)]
    pub flows: Prop<Vec<SankeyFlow>>,
    /// Small, default or large plot height.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What [`SankeyChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SankeyChartEvent {
    /// The pointer, the keys or a tap came to another node: its index, or none when they left.
    #[args(index)]
    Hover(Option<u32>),
}

/// Why `flows` between `n` nodes cannot be drawn: flows naming no node or not above zero, or a loop.
pub fn invalid(n: usize, flows: &[SankeyFlow]) -> Option<String> {
    if let Some(why) = crate::headless::chart::invalid(flows.iter().map(|f| &f.value)) {
        return Some(why);
    }
    let bad = flows
        .iter()
        .filter(|f| f.from as usize >= n || f.to as usize >= n || f.value <= 0.0)
        .count();
    if bad > 0 {
        return Some(copy::CHART_NOT_NUMBER.replace("{n}", &bad.to_string()));
    }
    // Kahn's order: a node left over sits on a loop.
    let mut ins = vec![0usize; n];
    for f in flows {
        ins[f.to as usize] += 1;
    }
    let mut ready: Vec<usize> = (0..n).filter(|&i| ins[i] == 0).collect();
    let mut done = 0;
    while let Some(i) = ready.pop() {
        done += 1;
        for f in flows.iter().filter(|f| f.from as usize == i) {
            ins[f.to as usize] -= 1;
            if ins[f.to as usize] == 0 {
                ready.push(f.to as usize);
            }
        }
    }
    (done < n).then(|| copy::SANKEY_CYCLE.to_string())
}

/// What screen readers and the readout give for node `i`: every flow into and out of it.
pub fn node_text(nodes: &[SharedString], flows: &[SankeyFlow], i: usize) -> String {
    let name = |k: u32| nodes.get(k as usize).map_or("", |s| s.as_str());
    flows
        .iter()
        .filter(|f| f.from as usize == i || f.to as usize == i)
        .map(|f| {
            copy::SANKEY_LINK
                .replace("{from}", name(f.from))
                .replace("{to}", name(f.to))
                .replace("{value}", &number(f.value))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// NSH's sankey: nodes in the accent, ribbons in the muted foreground, names in mono; the pointer, Left and Right, or a tap on a touch screen step through the nodes.
#[component]
pub fn SankeyChart(props: SankeyChartProps, cx: Scope<SankeyChartEvent>) -> impl IntoElement {
    let hovered = signal(None::<u32>);
    let count = move || props.nodes.with(|n| n.len());
    let problem = computed(move || {
        let out = props.flows.with(|f| invalid(count(), f));
        if let Some(e) = &out {
            log::error!("SankeyChart: {e}");
        }
        out
    });
    let readout = move || -> SharedString {
        match (hovered.get(), problem.with(Option::is_none)) {
            (Some(i), true) => props
                .nodes
                .with(|n| props.flows.with(|f| node_text(n, f, i as usize)))
                .into(),
            _ => SharedString::default(),
        }
    };
    let pick_one = move |index: Option<u32>| {
        hovered.set(index);
        cx.emit(SankeyChartEvent::Hover(index));
    };
    let focused = signal(false);
    let step = move |by: i32| {
        let n = count() as i32;
        if n > 0 {
            let at = hovered
                .get_untracked()
                .map_or(if by > 0 { -1 } else { n }, |i| i as i32);
            pick_one(Some((at + by).rem_euclid(n) as u32));
        }
    };
    bind_while(move || focused.get(), &[("right", 1), ("left", -1)], step);
    effect(move || {
        let text = readout();
        if cfg!(target_arch = "wasm32") && !text.is_empty() {
            announce_for_accessibility(text.to_string());
        }
    });
    let shape = computed(move || match problem.get() {
        Some(e) => Err(e),
        None => Ok(count() > 0 && props.flows.with(|f| !f.is_empty())),
    });
    let chart = move || -> AnyElement {
        match shape.get() {
            Err(e) => return notice(SharedString::from(e)).into_element(),
            Ok(false) => return empty().into_element(),
            Ok(true) => {}
        }
        let ribbons = sankey()
            .links(move || {
                props.flows.with(|f| {
                    SankeyLinks::new(f.iter().map(|f| (f.from as usize, f.to as usize, f.value)))
                })
            })
            .node_width(px(8.0))
            .node_padding(px(16.0))
            .node_style(|s| s.fill_color(move || theme().primary))
            .link_style(|s| s.fill_color(move || theme().muted_foreground))
            .node_label(RowText::from_fn(move |i| {
                props
                    .nodes
                    .with_untracked(|n| n.get(i).cloned().unwrap_or_default())
            }))
            .node_label_style(|s| {
                s.font_family(FONT_MONO.family)
                    .text_size(TEXT_LABEL)
                    .font_weight(WEIGHT_VALUE)
                    .text_color(move || theme().foreground)
            });
        let plot = plot()
            .data(move || Rows::from_columns(count(), Vec::<(SharedString, Vec<f64>)>::new()))
            .w_full()
            .h(move || plot_height(props.size.get()))
            .motion(plot_motion())
            .accessibility_label(move || Some(props.label.get()))
            .accessibility_value(move || PlotAccessibilityValue {
                text: Some(readout()),
                ..Default::default()
            })
            .on_hover_change(hover_to(pick_one))
            .child(ribbons);
        // NSH keeps the nodes' places private and steps its keys along an x scale a sankey lacks: Left and Right step the nodes while it has the focus, a tap on a touch screen to the next.
        let me = element_ref();
        me.on_focus_in(move || focused.set(true));
        me.on_focus_out(move || focused.set(false));
        view()
            .w_full()
            .element_ref(&me)
            .when(!is_desktop(), |v| v.on_press(move || step(1)))
            .child(plot)
            .into_element()
    };
    frame(props.label, readout, dynamic(chart))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(from: u32, to: u32, value: f64) -> SankeyFlow {
        SankeyFlow { from, to, value }
    }

    #[test]
    fn flows_must_name_nodes_and_never_loop() {
        assert_eq!(invalid(3, &[f(0, 1, 2.0), f(1, 2, 1.0)]), None);
        assert_eq!(
            invalid(3, &[f(0, 1, 2.0), f(1, 0, 1.0)]).unwrap(),
            "Flows form a loop"
        );
        assert_eq!(
            invalid(2, &[f(0, 5, 1.0), f(0, 1, 0.0)]).unwrap(),
            "Values that are not numbers: 2"
        );
    }

    #[test]
    fn a_node_reads_every_flow_through_it() {
        let names: Vec<SharedString> = ["Kick", "Drum bus", "Main"]
            .map(SharedString::from)
            .to_vec();
        let s = node_text(&names, &[f(0, 1, 3.0), f(1, 2, 3.0)], 1);
        assert_eq!(s, "Kick to Drum bus: 3; Drum bus to Main: 3");
    }
}
