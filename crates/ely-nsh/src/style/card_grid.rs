//! CardGrid: cards in equal columns; Masonry packs each card under the shortest column.

use nsh_core::{element::is_desktop, prelude::*};

use super::{
    card::card,
    grid::columns,
    stack::space,
    tokens::{LINE, SPACE_SMALL, Size, focus_ring},
    typography::{body, label, value},
};
use crate::alias;
use nsh_base::theme;

/// One card of a [`CardGrid`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct CardGridItem {
    /// The card's uppercase label; empty shows none.
    pub title: SharedString,
    /// A figure under the label, monospace; empty shows none.
    pub value: SharedString,
    /// What it holds.
    pub body: SharedString,
}

/// What a screen reader says for a card: its label, figure and text, as the card button hides what it holds.
fn spoken(item: &CardGridItem) -> SharedString {
    [&item.title, &item.value, &item.body]
        .into_iter()
        .filter(|s| !s.is_empty())
        .map(|s| s.as_str())
        .collect::<Vec<_>>()
        .join(", ")
        .into()
}

/// The look of a [`CardGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardGridVariant {
    /// Rows of equal cells.
    #[default]
    Default,
    /// Each card under the shortest column, so cards of any height pack tight.
    Masonry,
}

/// The props of [`CardGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardGridProps {
    /// The name above it, uppercased; also what screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The cards, in reading order.
    #[prop(default)]
    pub items: Prop<Vec<CardGridItem>>,
    /// Columns on desktops, 1 to 12; phones keep at most two.
    #[prop(default = 3)]
    pub columns: Prop<u16>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CardGridVariant>,
    /// The gap and card padding: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`CardGrid`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardGridEvent {
    /// A card was pressed (a tap, a click, or Return on it), by index.
    Press(u32),
}

/// Characters per line a card is guessed to hold before it is measured.
const GUESS_CHARS: f32 = 32.0;

/// Each card's column and top, and the tallest column's height: each card in turn goes under the column whose height so far, gaps between its cards included, is least; unmeasured cards are guessed from their text.
pub fn place(
    heights: &[Option<f32>],
    bodies: &[usize],
    count: usize,
    gap: f32,
) -> (Vec<(usize, f32)>, f32) {
    let mut places = Vec::with_capacity(bodies.len());
    let mut used = vec![false; count.max(1)];
    let mut tall = vec![0.0_f32; count.max(1)];
    for (i, chars) in bodies.iter().enumerate() {
        let h = heights
            .get(i)
            .copied()
            .flatten()
            .unwrap_or(48.0 + (*chars as f32 / GUESS_CHARS).ceil() * 20.0);
        let at = (0..tall.len())
            .min_by(|a, b| tall[*a].total_cmp(&tall[*b]))
            .unwrap_or(0);
        if used[at] {
            tall[at] += gap;
        }
        used[at] = true;
        places.push((at, tall[at]));
        tall[at] += h;
    }
    (places, tall.into_iter().fold(0.0, f32::max))
}

/// Pressable cards built on [`Card`](super::card::Card); the look is fixed when it is built.
#[component]
pub fn CardGrid(props: CardGridProps, cx: Scope<CardGridEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let count = move || columns(props.columns.get(), desktop) as usize;
    let gap = move || space(props.size.get());
    let heights = signal(Vec::<Option<f32>>::new());
    let face = move |at: usize| {
        let item = move || props.items.with(|i| i.get(at).cloned().unwrap_or_default());
        view()
            .role(AccessibilityRole::Button)
            .focusable(true)
            .label(move || spoken(&item()))
            .on_press(move || cx.emit(CardGridEvent::Press(at as u32)))
            .rounded(px(8.0))
            .focus(focus_ring)
            .active(|s| {
                s.outline(LINE)
                    .outline_color(move || theme().foreground)
                    .outline_offset(px(0.0))
            })
            .on_layout(move |b: &Bounds<Points>| {
                let h = b.size.height.0;
                let known = heights.with_untracked(|v| v.get(at).copied().flatten());
                if known.is_none_or(|k| (k - h).abs() > 0.5) {
                    heights.update(|v| {
                        if v.len() <= at {
                            v.resize(at + 1, None);
                        }
                        v[at] = Some(h);
                    });
                }
            })
            .child(
                card()
                    .label(move || item().title)
                    .size(props.size)
                    .child(when(
                        move || !item().value.is_empty(),
                        move || value(move || item().value),
                    ))
                    .child(body(move || item().body)),
            )
    };
    let cards = match props.variant.get_untracked() {
        CardGridVariant::Default => view()
            .grid()
            .w_full()
            .grid_cols(move || count() as u16)
            .gap(gap)
            .child(each(
                move || (0..props.items.with(|i| i.len())).collect::<Vec<_>>(),
                |i| *i,
                move |i, _| face(i.get_untracked()),
            )),
        CardGridVariant::Masonry => {
            // One flat list in reading order, each card placed in its column: a card that changes column keeps its element and focus.
            let width = signal(0.0_f32);
            let layout = computed(move || {
                let bodies: Vec<usize> = props
                    .items
                    .with(|i| i.iter().map(|c| c.body.chars().count()).collect());
                place(&heights.get(), &bodies, count(), gap().0)
            });
            let column_width = move || {
                let n = count().max(1) as f32;
                ((width.get() - gap().0 * (n - 1.0)) / n).max(0.0)
            };
            let at = move |i: usize| layout.with(|(p, _)| p.get(i).copied().unwrap_or((0, 0.0)));
            view()
                .relative()
                .w_full()
                .h(move || px(layout.with(|(_, h)| *h)))
                .on_layout(move |b: &Bounds<Points>| {
                    if (width.get_untracked() - b.size.width.0).abs() > 0.5 {
                        width.set(b.size.width.0);
                    }
                })
                .child(each(
                    move || (0..props.items.with(|i| i.len())).collect::<Vec<_>>(),
                    |i| *i,
                    move |i, _| {
                        let i = i.get_untracked();
                        face(i)
                            .absolute()
                            .left(move || px(at(i).0 as f32 * (column_width() + gap().0)))
                            .top(move || px(at(i).1))
                            .w(move || px(column_width()))
                    },
                ))
        }
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(cards)
}

alias!(
    CardGrid,
    CardGridVariant::Masonry,
    #[doc = "Cards of any height packed under the shortest column."]
    Masonry
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_card_goes_under_the_shortest_column() {
        let heights = [Some(200.0), Some(50.0), Some(50.0), Some(50.0)];
        assert_eq!(
            place(&heights, &[0, 0, 0, 0], 2, 0.0),
            (vec![(0, 0.0), (1, 0.0), (1, 50.0), (1, 100.0)], 200.0)
        );
        assert_eq!(
            place(&[], &[0, 0, 0], 3, 24.0).0,
            vec![(0, 0.0), (1, 0.0), (2, 0.0)]
        );
        assert_eq!(place(&[], &[1], 0, 24.0).0, vec![(0, 0.0)]);
    }

    #[test]
    fn the_gaps_between_cards_count_toward_a_column() {
        let heights = [Some(90.0), Some(160.0), Some(60.0), Some(10.0)];
        assert_eq!(
            place(&heights, &[0, 0, 0, 0], 2, 24.0),
            (vec![(0, 0.0), (1, 0.0), (0, 114.0), (1, 184.0)], 194.0)
        );
    }

    #[test]
    fn a_card_reads_its_label_figure_and_text() {
        let item = CardGridItem {
            title: "Drums".into(),
            value: "024".into(),
            body: "Dry".into(),
        };
        assert_eq!(spoken(&item), "Drums, 024, Dry");
    }
}
