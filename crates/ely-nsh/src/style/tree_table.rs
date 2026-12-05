//! TreeTable: rows that nest; a row with rows under it opens and closes from a chevron before its first cell.

use std::{collections::HashSet, f32::consts::FRAC_PI_2};

use nsh_base::{
    DataTableCell, DataTableColumn, DataTablePress, DataTableRows, DataTableSelection, theme,
};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    data_table::{base, metrics},
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_MONO, Size, WEIGHT_VALUE},
};
use crate::headless::{keys::bind_while, motion::QUICK_MS};

/// One row of a [`TreeTable`], in reading order: its children follow it one level deeper.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TreeTableNode {
    /// Who it is, unique among the rows.
    pub key: SharedString,
    /// How deep it sits; 0 for the top.
    pub depth: u32,
    /// Its cells, in column order.
    pub cells: Vec<SharedString>,
}

/// The look of a [`TreeTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TreeTableVariant {
    /// Rows start closed.
    #[default]
    Default,
    /// Rows start open.
    Expanded,
}

/// The props of [`TreeTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeTableProps {
    /// What screen readers call the table.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The columns; the first holds the chevrons.
    #[prop(default)]
    pub columns: Prop<Vec<DataTableColumn>>,
    /// The rows, each followed by its children.
    #[prop(default)]
    pub nodes: Prop<Vec<TreeTableNode>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<TreeTableVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`TreeTable`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeTableEvent {
    /// A row opened (`true`) or closed (`false`), by key.
    #[args(key, open)]
    Toggle(SharedString, bool),
}

/// Whether the row at `at` has rows under it.
fn parent(nodes: &[TreeTableNode], at: usize) -> bool {
    nodes.get(at + 1).is_some_and(|n| n.depth > nodes[at].depth)
}

/// The rows shown: each whose ancestors are all open.
fn shown(nodes: &[TreeTableNode], open: &HashSet<SharedString>) -> Vec<usize> {
    let mut hide_below = None;
    let mut out = Vec::new();
    for (i, n) in nodes.iter().enumerate() {
        if hide_below.is_some_and(|d| n.depth > d) {
            continue;
        }
        hide_below = (parent(nodes, i) && !open.contains(&n.key)).then_some(n.depth);
        out.push(i);
    }
    out
}

fn rows(nodes: &[TreeTableNode], columns: &[DataTableColumn], at: &[usize]) -> DataTableRows {
    columns
        .iter()
        .enumerate()
        .fold(DataTableRows::new(at.len()), |rows, (c, col)| {
            rows.texts(
                &col.key,
                at.iter()
                    .map(|&i| nodes[i].cells.get(c).cloned().unwrap_or_default()),
            )
        })
}

/// Indent per level.
const STEP: f32 = 16.0;

/// Keys that open and close the selected row while the table has the focus.
const KEYS: &[(&str, bool)] = &[("right", true), ("left", false)];

/// The house table with its first column drawn here: indent, chevron, text. A press on a parent row, or Right and Left on the selected one, opens and closes it, through the table's own hit layer.
#[component]
pub fn TreeTable(props: TreeTableProps, cx: Scope<TreeTableEvent>) -> impl IntoElement {
    let open = signal(match props.variant.get_untracked() {
        TreeTableVariant::Default => HashSet::new(),
        TreeTableVariant::Expanded => props
            .nodes
            .with_untracked(|n| n.iter().map(|n| n.key.clone()).collect()),
    });
    let at = computed(move || props.nodes.with(|n| open.with(|o| shown(n, o))));
    let selected = signal(None::<u32>);
    let focused = signal(false);
    let set = move |row: u32, now: Option<bool>| {
        let Some(node) = at.with_untracked(|a| a.get(row as usize).copied()) else {
            return;
        };
        let (key, folder) = props
            .nodes
            .with_untracked(|n| (n[node].key.clone(), parent(n, node)));
        let was = open.with_untracked(|o| o.contains(&key));
        let next = now.unwrap_or(!was);
        if !folder || next == was {
            return;
        }
        open.update(|o| {
            if next {
                o.insert(key.clone())
            } else {
                o.remove(&key)
            };
        });
        cx.emit(TreeTableEvent::Toggle(key, next));
    };
    bind_while(
        move || focused.get() && selected.get().is_some(),
        KEYS,
        move |opening| {
            if let Some(row) = selected.get_untracked() {
                set(row, Some(opening));
            }
        },
    );
    let size = props.size;
    let cell = move |cell: &DataTableCell| {
        let text_size = metrics(size.get_untracked(), is_desktop()).text;
        let ink = cell.selected;
        let body = text(cell.text.clone())
            .flex_1()
            .font_family(FONT_MONO.family)
            .font_weight(WEIGHT_VALUE)
            .text_size(px(text_size))
            .text_color(move || {
                if ink {
                    theme().primary_foreground
                } else {
                    theme().foreground
                }
            });
        let row = view()
            .flex_row()
            .items_center()
            .flex_1()
            .self_stretch()
            .px(px(12.0));
        if cell.column != 0 {
            return row.child(body);
        }
        let node = at.with_untracked(|a| a.get(cell.row as usize).copied());
        let Some(node) = node else {
            return row.child(body);
        };
        let (key, depth, folder) = props
            .nodes
            .with_untracked(|n| (n[node].key.clone(), n[node].depth, parent(n, node)));
        let is_open = move || open.with(|o| o.contains(&key));
        let chevron = folder.then(|| {
            canvas(move || {
                let ink = if ink {
                    theme().primary_foreground
                } else {
                    theme().muted_foreground
                };
                paint(Glyph::ChevronDown, 12.0, resolve(ink))
            })
            .size(px(12.0))
            .rotate(move || Radians(if is_open() { 0.0 } else { -FRAC_PI_2 }))
            .transition_transform()
            .duration(QUICK_MS)
        });
        row.gap(px(8.0))
            .child(view().w(px(STEP * depth as f32)))
            .child(view().w(px(CHEVRON)).flex_shrink_0().children(chevron))
            .child(body)
    };
    let shape = element_ref();
    shape.on_focus_in(move || focused.set(true));
    shape.on_focus_out(move || focused.set(false));
    let table = base(props.label, props.size)
        .columns(props.columns)
        .data(move || at.with(|a| props.nodes.with(|n| props.columns.with(|c| rows(n, c, a)))))
        .render_cell(cell)
        .on_selection_change(move |s: &Option<DataTableSelection>| {
            selected.set(s.and_then(|s| s.row));
        })
        .on_row_press(move |press: &DataTablePress| set(press.row, None));
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .element_ref(&shape)
        .child(table)
}

/// Width the chevron takes, kept by leaves so labels at one depth align.
const CHEVRON: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn node(key: &'static str, depth: u32) -> TreeTableNode {
        TreeTableNode {
            key: key.into(),
            depth,
            cells: vec![key.into()],
        }
    }

    #[test]
    fn closed_rows_hide_everything_under_them() {
        let nodes = [
            node("a", 0),
            node("a1", 1),
            node("a1x", 2),
            node("b", 0),
            node("b1", 1),
        ];
        assert_eq!(shown(&nodes, &HashSet::new()), [0, 3]);
        let open: HashSet<SharedString> = ["a".into()].into();
        assert_eq!(shown(&nodes, &open), [0, 1, 3]);
        let open: HashSet<SharedString> = ["a".into(), "a1".into()].into();
        assert_eq!(shown(&nodes, &open), [0, 1, 2, 3]);
    }

    #[test]
    fn leaves_are_not_parents() {
        let nodes = [node("a", 0), node("a1", 1), node("b", 0)];
        assert!(parent(&nodes, 0));
        assert!(!parent(&nodes, 1));
        assert!(!parent(&nodes, 2));
    }
}
