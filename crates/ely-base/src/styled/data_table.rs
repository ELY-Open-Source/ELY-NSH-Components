//! 0141 DataTable: sortable columns over a virtualized list in the look of reference image 7 ORDERBOOKLADDER.

use std::{cmp::Ordering, rc::Rc};

use nsh_core::prelude::*;

use crate::{
    Size,
    adaptive::touch_height,
    motion::state_transition,
    tokens::{color, radius, size, space, stroke, text},
};

/// The look of a [`DataTable`]; `outline` is the zero value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum DataTableVariant {
    /// Bone rows on hairlines (image 7 ORDERBOOKLADDER).
    #[default]
    Outline,
    /// Every other row in the muted fill.
    Striped,
}

/// The props of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProps {
    /// The column titles, shown upper case; the first column reads left, the others right.
    pub columns: Prop<Vec<SharedString>>,
    /// The rows, one text per column.
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// What screen readers call it.
    pub label: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DataTableVariant>,
    /// The row height: 24, 32 or 40 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`DataTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableEvent {
    /// The row at this index of `rows` was pressed.
    Select(u32),
}

/// A row's height, grown to 44 pt on touch idioms: rows abut, so slop would overlap.
fn row_height(size: Size) -> Points {
    touch_height(match size {
        Size::Small => size::CONTROL_SMALL,
        Size::Default => size::CONTROL,
        Size::Large => size::CONTROL_LARGE,
    })
}

/// Rows the table shows at once.
const VISIBLE: f32 = 12.0;

/// A cell's number, if it reads as one once group commas, signs and percent marks are left out.
fn number(cell: &str) -> Option<f64> {
    let digits: String = cell
        .chars()
        .filter(|c| !matches!(c, ',' | '+' | '%'))
        .collect();
    digits.parse().ok()
}

/// The order of `rows` by `column`: numbers by value before texts, texts by their order.
fn sorted(rows: &[Vec<SharedString>], column: usize, ascending: bool) -> Vec<u32> {
    let cells: Vec<&str> = rows
        .iter()
        .map(|row| row.get(column).map_or("", |s| s.as_ref()))
        .collect();
    let numbers: Vec<Option<f64>> = cells.iter().map(|c| number(c)).collect();
    let mut order: Vec<u32> = (0..rows.len() as u32).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = if ascending {
            (a as usize, b as usize)
        } else {
            (b as usize, a as usize)
        };
        match (numbers[a], numbers[b]) {
            (Some(x), Some(y)) => x.total_cmp(&y),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => cells[a].cmp(cells[b]),
        }
    });
    order
}

/// A table whose header sorts by a column (press again to reverse) and whose rows are created only near the screen.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let sort = signal(None::<(usize, bool)>);
    let selected = signal(None::<u32>);
    let order = computed(move || {
        Rc::new(props.rows.with(|rows| match sort.get() {
            Some((column, ascending)) => sorted(rows, column, ascending),
            None => (0..rows.len() as u32).collect(),
        }))
    });
    let label = text::LABEL;
    let body = text::BODY;
    let head = view()
        .flex_row()
        .h(move || row_height(props.size.get()))
        .border_b(stroke::BORDER)
        .border_color(color::border)
        .child(dynamic(move || {
            props.columns.with(|columns| {
                columns
                    .iter()
                    .enumerate()
                    .map(|(c, title)| {
                        let mark = move || match sort.get() {
                            Some((s, true)) if s == c => " ▲",
                            Some((s, false)) if s == c => " ▼",
                            _ => "",
                        };
                        let title = title.clone();
                        state_transition(
                            nsh_base::button()
                                .flex_1()
                                .flex_row()
                                .items_center()
                                .px(space::S2)
                                .map(|b| {
                                    if c == 0 {
                                        b.justify_start()
                                    } else {
                                        b.justify_end()
                                    }
                                })
                                .hover(|s| s.bg(color::muted))
                                .focus(|s| s.bg(color::muted))
                                .on_press(move || {
                                    sort.update(|s| {
                                        *s = match *s {
                                            Some((at, true)) if at == c => Some((c, false)),
                                            _ => Some((c, true)),
                                        }
                                    })
                                })
                                .child(
                                    text(move || format!("{title}{}", mark()))
                                        .font_family(label.font)
                                        .font_weight(FontWeight(label.weight))
                                        .text_size(label.size)
                                        .line_height(label.line_height)
                                        .uppercase()
                                        .text_color(color::muted_foreground)
                                        .number_of_lines(1),
                                ),
                        )
                    })
                    .collect::<Vec<_>>()
            })
        }));
    let count = move || props.rows.with(Vec::len);
    let list = virtual_list(count, move |at| {
        let index = move || order.with(|o| o[at.index()]);
        let fill = move || match (selected.get() == Some(index()), props.variant.get()) {
            (true, _) => color::primary(),
            (false, DataTableVariant::Striped) if at.index() % 2 == 1 => color::muted(),
            _ => color::card(),
        };
        let ink = move || {
            if selected.get() == Some(index()) {
                color::primary_foreground()
            } else {
                color::card_foreground()
            }
        };
        state_transition(
            nsh_base::button()
                .flex_row()
                .items_center()
                .h(move || row_height(props.size.get()))
                .border_b(stroke::HAIRLINE)
                .border_color(color::border)
                .bg(fill)
                .hover(|s| s.bg(color::muted))
                .on_press(move || {
                    selected.set(Some(index()));
                    cx.emit(DataTableEvent::Select(index()));
                })
                .child(dynamic(move || {
                    (0..props.columns.with(Vec::len))
                        .map(|c| {
                            text(move || {
                                props.rows.with(|rows| {
                                    rows[index() as usize].get(c).cloned().unwrap_or_default()
                                })
                            })
                            .flex_1()
                            .px(space::S2)
                            .map(|t| {
                                if c == 0 {
                                    t.text_left()
                                } else {
                                    t.text_right()
                                }
                            })
                            .font_family(body.font)
                            .font_weight(FontWeight(body.weight))
                            .text_size(body.size)
                            .line_height(body.line_height)
                            .text_color(ink)
                            .number_of_lines(1)
                        })
                        .collect::<Vec<_>>()
                })),
        )
    })
    .estimated_item_size(move || row_height(props.size.get()))
    .flex_1()
    .accessible(false)
    .role(AccessibilityRole::List)
    .label(props.label);
    let viewport = signal(0.0_f32);
    let width = move || px(viewport.get().max(column_min() * props.columns.with(Vec::len) as f32));
    let table = view().w(width).child(head).child(list);
    let pan = scroll()
        .horizontal()
        .flex_1()
        .on_layout(move |frame: &Bounds<Points>| viewport.set(frame.size.width.0))
        .child(table);
    view()
        .h(move || px(row_height(props.size.get()).0 * (VISIBLE + 1.0)))
        .rounded(radius::MICRO)
        .border(stroke::BORDER)
        .border_color(color::border)
        .bg(color::card)
        .overflow_hidden()
        .child(pan)
}

/// The narrowest a column gets, about 12 characters of body type; narrower tables scroll sideways.
fn column_min() -> f32 {
    3.0 * size::CONTROL.0
}
