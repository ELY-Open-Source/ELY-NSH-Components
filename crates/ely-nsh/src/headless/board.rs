//! Where a board's card lands: a key, an assistive action or a drag moves it between columns and places.

/// One step a card takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shift {
    Left,
    Right,
    Up,
    Down,
}

/// The column and final place of the card at (`column`, `index`) after `shift`; `None` when it cannot go there.
pub fn shifted(
    lens: &[usize],
    column: usize,
    index: usize,
    shift: Shift,
) -> Option<(usize, usize)> {
    match shift {
        Shift::Left => column.checked_sub(1).map(|c| (c, index.min(lens[c]))),
        Shift::Right => {
            (column + 1 < lens.len()).then(|| (column + 1, index.min(lens[column + 1])))
        }
        Shift::Up => index.checked_sub(1).map(|i| (column, i)),
        Shift::Down => (index + 1 < lens[column]).then_some((column, index + 1)),
    }
}

/// Where a card dragged by (`dx`, `dy`) lands: columns `pitch_x` apart; in the column, before the first card whose middle is below the dragged card's middle. `places` holds each column's cards as (top, height); `None` when it stays or a column's cards are not all measured.
pub fn dropped(
    places: &[Vec<(f32, f32)>],
    column: usize,
    index: usize,
    (dx, dy): (f32, f32),
    pitch_x: f32,
) -> Option<(usize, usize)> {
    let (top, height) = *places.get(column)?.get(index)?;
    let steps = if pitch_x > 0.0 {
        (dx / pitch_x).round() as i64
    } else {
        0
    };
    let last = places.len() as i64 - 1;
    let to = (column as i64 + steps).clamp(0, last.max(0)) as usize;
    let middle = top + height / 2.0 + dy;
    let at = places[to]
        .iter()
        .enumerate()
        .filter(|(i, _)| to != column || *i != index)
        .filter(|(_, (t, h))| t + h / 2.0 < middle)
        .count();
    ((to, at) != (column, index)).then_some((to, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_one_column_or_one_place_and_stop_at_the_edges() {
        let lens = [3, 1, 0];
        assert_eq!(shifted(&lens, 0, 2, Shift::Right), Some((1, 1)));
        assert_eq!(shifted(&lens, 1, 0, Shift::Right), Some((2, 0)));
        assert_eq!(shifted(&lens, 0, 0, Shift::Left), None);
        assert_eq!(shifted(&lens, 2, 0, Shift::Right), None);
        assert_eq!(shifted(&lens, 0, 0, Shift::Up), None);
        assert_eq!(shifted(&lens, 0, 1, Shift::Down), Some((0, 2)));
        assert_eq!(shifted(&lens, 0, 2, Shift::Down), None);
    }

    #[test]
    fn a_drag_lands_by_the_measured_middles_of_cards_of_any_height() {
        let places = vec![
            vec![(0.0, 40.0), (52.0, 200.0), (264.0, 40.0)],
            vec![(0.0, 120.0), (132.0, 40.0)],
            vec![],
        ];
        assert_eq!(dropped(&places, 0, 0, (10.0, 5.0), 300.0), None);
        assert_eq!(dropped(&places, 0, 0, (0.0, 140.0), 300.0), Some((0, 1)));
        assert_eq!(dropped(&places, 0, 2, (0.0, -150.0), 300.0), Some((0, 1)));
        assert_eq!(dropped(&places, 0, 0, (310.0, 120.0), 300.0), Some((1, 1)));
        assert_eq!(dropped(&places, 0, 0, (310.0, 40.0), 300.0), Some((1, 0)));
        assert_eq!(dropped(&places, 0, 2, (900.0, 0.0), 300.0), Some((2, 0)));
        assert_eq!(
            dropped(&places, 1, 0, (-999.0, -999.0), 300.0),
            Some((0, 0))
        );
        assert_eq!(dropped(&places, 0, 3, (0.0, 0.0), 300.0), None);
    }
}
