//! Where the active row of a one-stop list goes on a key.

/// A move of the active row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
}

/// The row after `step` from `at` among `count` rows, `page` rows to a page; 0 when there are none.
pub fn stepped(at: u32, count: u32, step: Step, page: u32) -> u32 {
    let last = count.saturating_sub(1);
    let page = page.max(1);
    let to = match step {
        Step::Up => at.saturating_sub(1),
        Step::Down => at.saturating_add(1),
        Step::PageUp => at.saturating_sub(page),
        Step::PageDown => at.saturating_add(page),
        Step::Home => 0,
        Step::End => last,
    };
    to.min(last)
}

/// Where the active row `at` goes so it is a served row: kept when served and in `view` (or no view is known), else the first served row in view, else the served row nearest the view; `at` when nothing is served.
pub fn served_row(
    at: u32,
    view: Option<std::ops::Range<u32>>,
    served: std::ops::Range<u32>,
) -> u32 {
    if served.is_empty() {
        return at;
    }
    let Some(view) = view else {
        return at.clamp(served.start, served.end - 1);
    };
    if served.contains(&at) && view.contains(&at) {
        return at;
    }
    let (lo, hi) = (view.start.max(served.start), view.end.min(served.end));
    if lo < hi {
        lo
    } else if served.start >= view.end {
        served.start
    } else {
        served.end - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stay_among_the_rows() {
        assert_eq!(stepped(0, 400, Step::Up, 10), 0);
        assert_eq!(stepped(21, 400, Step::Down, 10), 22);
        assert_eq!(stepped(395, 400, Step::PageDown, 10), 399);
        assert_eq!(stepped(5, 400, Step::PageUp, 10), 0);
        assert_eq!(stepped(5, 400, Step::End, 10), 399);
        assert_eq!(stepped(9, 3, Step::Home, 10), 0);
        assert_eq!(stepped(9, 3, Step::Down, 10), 2);
        assert_eq!(stepped(0, 0, Step::End, 10), 0);
    }

    #[test]
    fn the_active_row_moves_to_a_served_row_in_view() {
        assert_eq!(served_row(0, Some(0..8), 10..11), 10);
        assert_eq!(served_row(0, Some(106..118), 0..400), 106);
        assert_eq!(served_row(110, Some(106..118), 0..400), 110);
        assert_eq!(served_row(399, Some(0..8), 0..400), 0);
        assert_eq!(served_row(5, Some(20..28), 0..10), 9);
        assert_eq!(served_row(5, None, 0..3), 2);
        assert_eq!(served_row(5, Some(0..8), 0..0), 5);
    }
}
