//! NodeEditor: nodes with input and output ports on a bounded area, joined by elbow wires; a header drags its node on the UI thread, arrows move a focused node, and pressing an output then an input links them.

use nsh_base::theme;
use nsh_core::{TransformKind, prelude::*};

use super::{
    adapt::touch_height,
    form_field::error_line,
    resolve,
    tokens::{FONT_MONO, LINE, RADIUS, Size, WEIGHT_VALUE, focus_ring},
    typography::label,
};
use crate::{
    copy,
    headless::{
        graph::{self, Shape, Wire},
        keys::bind_while,
        motion::QUICK_MS,
    },
};

/// One node of a [`NodeEditor`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct GraphNode {
    /// Its key, used by links and reported in `onMove`.
    pub id: SharedString,
    /// Its uppercase name.
    pub title: SharedString,
    /// Its left edge in the area, in points.
    pub x: f32,
    /// Its top edge in the area, in points.
    pub y: f32,
    /// Its input ports' names, top to bottom, on the left.
    pub inputs: Vec<SharedString>,
    /// Its output ports' names, top to bottom, on the right.
    pub outputs: Vec<SharedString>,
}

/// A wire from an output of one node to an input of another.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct GraphLink {
    /// The `id` of the node it leaves.
    pub from: SharedString,
    /// Which output, from 0.
    pub output: u32,
    /// The `id` of the node it enters.
    pub to: SharedString,
    /// Which input, from 0.
    pub input: u32,
}

/// The props of [`NodeEditor`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NodeEditorProps {
    /// What screen readers call the area.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The nodes; the app owns them and hears `onMove`.
    #[prop(default)]
    pub nodes: Prop<Vec<GraphNode>>,
    /// The wires; the app owns them and hears `onConnect` and `onDisconnect`.
    #[prop(default)]
    pub links: Prop<Vec<GraphLink>>,
    /// The area's height: 320, 400 or 480 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No moving or linking.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`NodeEditor`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NodeEditorEvent {
    /// A node was dragged or moved by the arrows: its `id` and new left and top.
    #[args(id, x, y)]
    Move(SharedString, f32, f32),
    /// An output then an input were pressed: the wire asked for.
    Connect(GraphLink),
    /// A linked input was pressed with no output chosen: the wire to remove.
    Disconnect(GraphLink),
}

/// A node's width, in points.
const WIDTH: f32 = 176.0;
/// How far the arrows move a node.
const STEP: f32 = 8.0;
/// Out of reach of any drag, for offsetting a bound value.
const FAR: f32 = 1.0e5;

const ARROWS: [(&str, (f32, f32)); 4] = [
    ("left", (-STEP, 0.0)),
    ("right", (STEP, 0.0)),
    ("up", (0.0, -STEP)),
    ("down", (0.0, STEP)),
];

fn area(size: Size) -> f32 {
    match size {
        Size::Small => 320.0,
        Size::Default => 400.0,
        Size::Large => 480.0,
    }
}

/// Header and port-row heights: 32 and 24 pt, 44 on touch.
fn rows() -> (f32, f32) {
    (touch_height(32.0), touch_height(24.0))
}

/// A port's spoken name.
fn port_name(template: &str, node: &str, port: &str) -> SharedString {
    template
        .replace("{node}", node)
        .replace("{port}", port)
        .into()
}

/// What screen readers hear for a wire: each end as its node's title and port name.
fn link_name(nodes: &[GraphNode], link: &GraphLink) -> Option<SharedString> {
    let end = |id: &str, port: u32, outputs: bool| {
        let n = nodes.iter().find(|n| n.id == id)?;
        let names = if outputs { &n.outputs } else { &n.inputs };
        Some(format!("{} {}", n.title, names.get(port as usize)?))
    };
    let from = end(&link.from, link.output, true)?;
    let to = end(&link.to, link.input, false)?;
    Some(
        copy::NODE_LINK
            .replace("{from}", &from)
            .replace("{to}", &to)
            .into(),
    )
}

/// `value` shifted by `by`, still bound to the drag.
fn shifted(value: &AnimatedValue, by: f32) -> AnimatedNode {
    value.interpolate(&[-FAR, FAR], &[-FAR + by, FAR + by])
}

/// The structure that rebuilds the area: ids, titles and ports, not positions.
fn shape(
    nodes: &[GraphNode],
) -> Vec<(
    SharedString,
    SharedString,
    Vec<SharedString>,
    Vec<SharedString>,
)> {
    nodes
        .iter()
        .map(|n| {
            (
                n.id.clone(),
                n.title.clone(),
                n.inputs.clone(),
                n.outputs.clone(),
            )
        })
        .collect()
}

/// The area rebuilds only when nodes are added, removed or renamed; positions move bound values, and wires re-record when the links change.
#[component]
pub fn NodeEditor(props: NodeEditorProps, cx: Scope<NodeEditorEvent>) -> impl IntoElement {
    let armed = signal(None::<(SharedString, u32)>);
    let focused = signal(None::<SharedString>);
    let structure = computed(move || props.nodes.with(|n| shape(n)));
    let resolved = computed(move || {
        props.nodes.with(|nodes| {
            props.links.with(|links| {
                let shapes: Vec<Shape> = nodes
                    .iter()
                    .map(|n| Shape {
                        id: &n.id,
                        inputs: n.inputs.len(),
                        outputs: n.outputs.len(),
                    })
                    .collect();
                let wires: Vec<Wire> = links
                    .iter()
                    .map(|l| Wire {
                        from: &l.from,
                        output: l.output as usize,
                        to: &l.to,
                        input: l.input as usize,
                    })
                    .collect();
                graph::resolve(&shapes, &wires)
            })
        })
    });
    let broken = move || resolved.with(|r| r.iter().filter(|x| x.is_none()).count());
    let position = move |id: &str| {
        props
            .nodes
            .with_untracked(|n| n.iter().find(|n| n.id == id).map(|n| (n.x, n.y)))
    };
    bind_while(
        move || focused.get().is_some() && !props.disabled.get(),
        &ARROWS,
        move |(dx, dy)| {
            let Some(id) = focused.get_untracked() else {
                return;
            };
            let Some((x, y)) = position(&id) else { return };
            cx.emit(NodeEditorEvent::Move(
                id,
                (x + dx).max(0.0),
                (y + dy).max(0.0),
            ));
        },
    );
    bind_while(
        move || armed.get().is_some(),
        &[("escape", ())],
        move |()| armed.set(None),
    );
    let press_input = move |to: SharedString, input: u32| {
        if props.disabled.get_untracked() {
            return;
        }
        match armed.get_untracked() {
            Some((from, output)) => {
                armed.set(None);
                log::info!("node link asked: {from}.{output} to {to}.{input}");
                cx.emit(NodeEditorEvent::Connect(GraphLink {
                    from,
                    output,
                    to,
                    input,
                }));
            }
            None => {
                let existing = props
                    .links
                    .with_untracked(|l| l.iter().find(|l| l.to == to && l.input == input).cloned());
                if let Some(link) = existing {
                    cx.emit(NodeEditorEvent::Disconnect(link));
                }
            }
        }
    };
    let press_output = move |from: SharedString, output: u32| {
        if props.disabled.get_untracked() {
            return;
        }
        let pick = Some((from, output));
        armed.set(if armed.get_untracked() == pick {
            None
        } else {
            pick
        });
    };
    let board = dynamic(move || {
        let nodes = structure.get();
        let (head, row) = rows();
        let values: Vec<(AnimatedValue, AnimatedValue)> = nodes
            .iter()
            .map(|(id, ..)| {
                let (x, y) = position(id).unwrap_or_default();
                (animated_value(x), animated_value(y))
            })
            .collect();
        let tracked = values.clone();
        effect(move || {
            props.nodes.with(|n| {
                for (node, (vx, vy)) in n.iter().zip(&tracked) {
                    vx.set(node.x);
                    vy.set(node.y);
                }
            })
        });
        let anchors = values.clone();
        let wires = canvas(move || {
            let ink = resolve(theme().muted_foreground);
            let start = Painter::new()
                .line_width(px(1.0))
                .stroke_color(ink)
                .begin_path();
            let joined = resolved.get();
            props
                .links
                .with(|links| {
                    links.iter().zip(&joined).fold(start, |p, (link, ends)| {
                        let Some((from, to)) = *ends else { return p };
                        let ((ox, oy), (ix, iy)) = (&anchors[from], &anchors[to]);
                        let out_y = shifted(oy, graph::port_y(link.output as usize, head, row));
                        let in_y = shifted(iy, graph::port_y(link.input as usize, head, row));
                        let bend_out = shifted(ox, WIDTH + 16.0);
                        p.move_to(&shifted(ox, WIDTH), &out_y)
                            .line_to(&bend_out, &out_y)
                            .line_to(&bend_out, &in_y)
                            .line_to(&shifted(ix, -16.0), &in_y)
                            .line_to(ix, &in_y)
                    })
                })
                .stroke()
        })
        .absolute()
        .inset_0()
        .accessibility_elements_hidden(true)
        .pointer_events(PointerEvents::None);
        let cards =
            nodes
                .into_iter()
                .zip(values)
                .map(|((id, title, inputs, outputs), (vx, vy))| {
                    node(
                        Node {
                            id,
                            title,
                            inputs,
                            outputs,
                            x: vx,
                            y: vy,
                        },
                        Board {
                            disabled: props.disabled,
                            nodes: props.nodes,
                            links: props.links,
                            armed,
                            focused,
                        },
                        move |id: SharedString, x: f32, y: f32| {
                            cx.emit(NodeEditorEvent::Move(id, x.max(0.0), y.max(0.0)))
                        },
                        press_input,
                        press_output,
                    )
                });
        view().absolute().inset_0().child(wires).children(cards)
    });
    view()
        .flex_col()
        .gap(px(8.0))
        .w_full()
        .child(when(
            move || broken() > 0,
            move || {
                error_line(move || {
                    SharedString::from(copy::NODE_INVALID.replace("{n}", &broken().to_string()))
                })
            },
        ))
        .child(
            view()
                .relative()
                .w_full()
                .h(move || px(area(props.size.get())))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .bg(move || theme().background)
                .overflow_hidden()
                .role(AccessibilityRole::Group)
                .label(props.label)
                .child(board),
        )
}

/// The area's state every node reads.
#[derive(Clone, Copy)]
struct Board {
    disabled: Prop<bool>,
    nodes: Prop<Vec<GraphNode>>,
    links: Prop<Vec<GraphLink>>,
    armed: Signal<Option<(SharedString, u32)>>,
    focused: Signal<Option<SharedString>>,
}

struct Node {
    id: SharedString,
    title: SharedString,
    inputs: Vec<SharedString>,
    outputs: Vec<SharedString>,
    x: AnimatedValue,
    y: AnimatedValue,
}

/// One node: a draggable header, then port rows with inputs on the left edge and outputs on the right.
fn node(
    n: Node,
    board: Board,
    moved: impl Fn(SharedString, f32, f32) + Copy + 'static,
    press_input: impl Fn(SharedString, u32) + Copy + 'static,
    press_output: impl Fn(SharedString, u32) + Copy + 'static,
) -> View {
    let Board {
        disabled,
        nodes,
        links,
        armed,
        focused,
    } = board;
    let (head, row) = rows();
    let Node {
        id,
        title,
        inputs,
        outputs,
        x,
        y,
    } = n;
    let height = graph::height(inputs.len(), outputs.len(), head, row);
    let header_id = id.clone();
    let blur_id = id.clone();
    let end_id = id.clone();
    let header = view()
        .h(px(head))
        .px(px(12.0))
        .justify_center()
        .cursor(Cursor::Move)
        .role(AccessibilityRole::Header)
        .label(title.clone())
        .focusable(move || !disabled.get())
        .focus(focus_ring)
        .on_focus(move || focused.set(Some(header_id.clone())))
        .on_blur(move || {
            if focused.get_untracked().as_ref() == Some(&blur_id) {
                focused.set(None);
            }
        })
        .pan_values(Some(&x), Some(&y))
        .pan_enabled(move || !disabled.get())
        .on_pan_end(move |e: &PanEvent| match (e.value_x, e.value_y) {
            (Some(nx), Some(ny)) => moved(end_id.clone(), nx, ny),
            _ => log::error!(target: "ely_nsh::node_editor", "a drag ended without its bound values; the node stays"),
        })
        .child(label(title.clone()).accessibility_elements_hidden(true));
    let port = |left: bool, index: usize, name: SharedString| {
        let node_id = id.clone();
        let spoken = port_name(
            if left {
                copy::NODE_INPUT
            } else {
                copy::NODE_OUTPUT
            },
            &title,
            &name,
        );
        let lit_id = id.clone();
        let lit = computed(move || {
            !left
                && armed.with(|a| {
                    a.as_ref()
                        .is_some_and(|(n, o)| *n == lit_id && *o == index as u32)
                })
        });
        let place = view()
            .absolute()
            .top(px(head + row * index as f32))
            .w(px(row))
            .h(px(row))
            .items_center()
            .justify_center()
            .role(AccessibilityRole::Button)
            .label({
                let here = id.clone();
                move || {
                    if !left {
                        return spoken.clone();
                    }
                    let fed = links.with(|l| {
                        l.iter()
                            .find(|l| l.to == here && l.input == index as u32)
                            .and_then(|l| nodes.with(|n| link_name(n, l)))
                    });
                    match fed {
                        Some(wire) => format!("{spoken}, {wire}").into(),
                        None => spoken.clone(),
                    }
                }
            })
            .accessibility_state(move || AccessibilityState {
                selected: lit.get(),
                disabled: disabled.get(),
                ..Default::default()
            })
            .focus(focus_ring)
            .on_press(move |_: &PressEvent| {
                if left {
                    press_input(node_id.clone(), index as u32)
                } else {
                    press_output(node_id.clone(), index as u32)
                }
            })
            .child(
                view()
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(px(2.0))
                    .border(LINE)
                    .border_color(move || theme().foreground)
                    .bg(move || {
                        if lit.get() {
                            theme().primary
                        } else {
                            theme().background
                        }
                    })
                    .transition_colors()
                    .duration(QUICK_MS),
            );
        if left {
            place.left(px(-row / 2.0))
        } else {
            place.right(px(-row / 2.0))
        }
    };
    let caption = |left: bool, index: usize, name: SharedString| {
        let c = text(name)
            .absolute()
            .top(px(head + row * index as f32))
            .h(px(row))
            .font_family(FONT_MONO.family)
            .font_weight(WEIGHT_VALUE)
            .text_size(px(11.0))
            .number_of_lines(1u32)
            .text_color(move || theme().muted_foreground)
            .accessibility_elements_hidden(true);
        if left {
            c.left(px(12.0))
        } else {
            c.right(px(12.0))
        }
    };
    let ins = inputs.iter().enumerate();
    let outs = outputs.iter().enumerate();
    view()
        .absolute()
        .left(px(0.0))
        .top(px(0.0))
        .w(px(WIDTH))
        .h(px(height))
        .bind_transform(TransformKind::TranslateX, &x)
        .bind_transform(TransformKind::TranslateY, &y)
        .rounded(RADIUS)
        .border(LINE)
        .border_color(move || theme().foreground)
        .bg(move || theme().background)
        .child(header)
        .children(ins.clone().map(|(i, n)| caption(true, i, n.clone())))
        .children(outs.clone().map(|(i, n)| caption(false, i, n.clone())))
        .children(ins.map(|(i, n)| port(true, i, n.clone())))
        .children(outs.map(|(i, n)| port(false, i, n.clone())))
        .opacity(move || if disabled.get() { 0.4_f32 } else { 1.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wire_is_named_by_its_ends() {
        let node = |id: &'static str, title: &'static str| GraphNode {
            id: id.into(),
            title: title.into(),
            inputs: vec!["in".into()],
            outputs: vec!["out".into()],
            ..Default::default()
        };
        let nodes = [node("a", "Preamp"), node("b", "Compressor")];
        let link = |output| GraphLink {
            from: "a".into(),
            output,
            to: "b".into(),
            input: 0,
        };
        assert_eq!(
            link_name(&nodes, &link(0)).as_deref(),
            Some("Preamp out to Compressor in")
        );
        assert_eq!(link_name(&nodes, &link(3)), None);
    }

    #[test]
    fn ports_are_named_by_node_and_port() {
        assert_eq!(
            port_name(copy::NODE_INPUT, "Preamp", "in"),
            "Preamp input in"
        );
        assert_eq!(
            port_name(copy::NODE_OUTPUT, "Preamp", "out"),
            "Preamp output out"
        );
        assert_eq!([area(Size::Small), area(Size::Large)], [320.0, 480.0]);
    }
}
