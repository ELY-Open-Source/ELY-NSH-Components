//! Desktop menus: a submenu opens after a hover delay, closes after a leave delay, and stays open while the pointer heads for it.

use nsh_core::geometry::{Bounds, Point};
use nsh_core::prelude::*;

/// Hovering an item this long opens its submenu.
pub const OPEN_DELAY_MS: f64 = 150.0;
/// Leaving the items this long closes the open submenu; also how long a pointer may rest on the way to it.
pub const CLOSE_DELAY_MS: f64 = 300.0;

/// Whether `p` lies in the triangle `t`, edges included; a flat triangle holds nothing.
pub fn in_triangle(p: Point<Points>, t: [Point<Points>; 3]) -> bool {
    let area = (t[1].x.0 - t[0].x.0) * (t[2].y.0 - t[0].y.0)
        - (t[1].y.0 - t[0].y.0) * (t[2].x.0 - t[0].x.0);
    if area.abs() < f32::EPSILON {
        return false;
    }
    let side = |a: Point<Points>, b: Point<Points>| {
        (b.x.0 - a.x.0) * (p.y.0 - a.y.0) - (b.y.0 - a.y.0) * (p.x.0 - a.x.0)
    };
    let (d1, d2, d3) = (side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0]));
    let negative = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let positive = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(negative && positive)
}

/// The triangle from `pointer` to the top and bottom corners of the submenu's edge that faces it.
pub fn safe_triangle(pointer: Point<Points>, sub: &Bounds<Points>) -> [Point<Points>; 3] {
    let x = if pointer.x.0 <= sub.left().0 {
        sub.left()
    } else {
        sub.right()
    };
    [pointer, point(x, sub.top()), point(x, sub.bottom())]
}

/// The role of a menu level's surface.
pub const MENU_ROLE: AccessibilityRole = AccessibilityRole::Menu;
/// The role of each item in it.
pub const ITEM_ROLE: AccessibilityRole = AccessibilityRole::Menuitem;

/// What a key does in a menu level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    Next,
    Previous,
    First,
    Last,
    Open,
    Close,
    Choose,
    Dismiss,
}

/// The keys a focused menu binds, in NSH keymap names.
pub const KEYS: &[(&str, MenuKey)] = &[
    ("down", MenuKey::Next),
    ("up", MenuKey::Previous),
    ("home", MenuKey::First),
    ("end", MenuKey::Last),
    ("right", MenuKey::Open),
    ("left", MenuKey::Close),
    ("enter", MenuKey::Choose),
    ("space", MenuKey::Choose),
    ("escape", MenuKey::Dismiss),
];

/// The item the focus moves to among `count` items from `at`; arrows wrap, as in desktop menus.
pub fn step(at: Option<usize>, count: usize, key: MenuKey) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match key {
        MenuKey::Next => Some(at.map_or(0, |i| (i + 1) % count)),
        MenuKey::Previous => Some(at.map_or(count - 1, |i| (i + count - 1) % count)),
        MenuKey::First => Some(0),
        MenuKey::Last => Some(count - 1),
        _ => at,
    }
}

/// One menu level: whose submenu shows, which item waits to take over, and where the pointer last was.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MenuAim {
    pub open: Option<usize>,
    pending: Option<(usize, f64)>,
    closing: Option<f64>,
    last: Option<Point<Points>>,
}

impl MenuAim {
    /// The pointer moved to `at` over `item` (`None`: off the items) at `now` ms; `sub` bounds the open submenu.
    pub fn moved(
        &mut self,
        at: Point<Points>,
        item: Option<usize>,
        sub: Option<Bounds<Points>>,
        now: f64,
    ) {
        let heading = match (self.last, sub, self.open) {
            (Some(from), Some(sub), Some(_)) => in_triangle(at, safe_triangle(from, &sub)),
            _ => false,
        };
        self.last = Some(at);
        if heading {
            // On its way to the open submenu: an item it crosses takes over only once the pointer rests on it.
            self.closing = None;
            self.pending = item
                .filter(|&i| Some(i) != self.open)
                .map(|i| (i, now + CLOSE_DELAY_MS));
            return;
        }
        match item {
            Some(i) if Some(i) == self.open => {
                self.pending = None;
                self.closing = None;
            }
            Some(i) => {
                // The item replaces the open submenu when its own delay ends.
                self.closing = None;
                let due = now + OPEN_DELAY_MS;
                self.pending = Some(match self.pending {
                    Some((p, at)) if p == i => (i, at.min(due)),
                    _ => (i, due),
                });
            }
            None => {
                self.pending = None;
                if self.open.is_some() && self.closing.is_none() {
                    self.closing = Some(now + CLOSE_DELAY_MS);
                }
            }
        }
    }

    /// The pointer entered the open submenu: nothing closes or switches.
    pub fn entered_submenu(&mut self) {
        self.pending = None;
        self.closing = None;
    }

    /// Keys and presses open `item` at once.
    pub fn open_now(&mut self, item: Option<usize>) {
        self.open = item;
        self.pending = None;
        self.closing = None;
    }

    /// Fires the timers due at `now`; returns when to look again.
    pub fn tick(&mut self, now: f64) -> Option<f64> {
        if let Some((i, at)) = self.pending
            && now >= at
        {
            self.open_now(Some(i));
        }
        if let Some(at) = self.closing
            && now >= at
        {
            self.open = None;
            self.closing = None;
        }
        match (self.pending.map(|p| p.1), self.closing) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }
}

/// What a key did to the open menus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuOutcome {
    /// The focus moved within a level, or nothing changed.
    Moved,
    /// A submenu opened with its first item focused.
    Opened,
    /// The innermost submenu closed; the focus is back on the item that opened it.
    Closed,
    /// The item at this path was chosen; every level closes and the focus returns to the trigger.
    Chosen(Vec<usize>),
    /// Escape closed every level; the focus returns to the trigger.
    Dismissed,
}

/// The keyboard focus through open menu levels: one focused item per level, outermost first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuFocus {
    path: Vec<Option<usize>>,
}

impl MenuFocus {
    /// A menu opened from its trigger, with nothing focused yet.
    pub fn opened() -> Self {
        Self { path: vec![None] }
    }

    /// The focused item of each open level.
    pub fn path(&self) -> &[Option<usize>] {
        &self.path
    }

    /// Applies `key`; `count` gives a level's item count and `has_submenu` whether an item opens one, both by the path to it.
    pub fn key(
        &mut self,
        key: MenuKey,
        count: impl Fn(&[usize]) -> usize,
        has_submenu: impl Fn(&[usize]) -> bool,
    ) -> MenuOutcome {
        let Some(&at) = self.path.last() else {
            return MenuOutcome::Moved;
        };
        let parents: Vec<usize> = self.path[..self.path.len() - 1]
            .iter()
            .flatten()
            .copied()
            .collect();
        let focused = at.map(|i| [parents.as_slice(), &[i]].concat());
        match key {
            MenuKey::Next | MenuKey::Previous | MenuKey::First | MenuKey::Last => {
                *self.path.last_mut().expect("a level is open") = step(at, count(&parents), key);
                MenuOutcome::Moved
            }
            MenuKey::Open | MenuKey::Choose if focused.as_deref().is_some_and(&has_submenu) => {
                self.path.push(Some(0));
                MenuOutcome::Opened
            }
            MenuKey::Choose => match focused {
                Some(item) => {
                    self.path.clear();
                    MenuOutcome::Chosen(item)
                }
                None => MenuOutcome::Moved,
            },
            MenuKey::Close if self.path.len() > 1 => {
                self.path.pop();
                MenuOutcome::Closed
            }
            MenuKey::Dismiss => {
                self.path.clear();
                MenuOutcome::Dismissed
            }
            MenuKey::Open | MenuKey::Close => MenuOutcome::Moved,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Point<Points> {
        point(px(x), px(y))
    }

    fn sub() -> Bounds<Points> {
        Bounds::new(at(200.0, 40.0), size(px(160.0), px(200.0)))
    }

    #[test]
    fn the_triangle_reaches_the_near_edge_of_the_submenu() {
        let t = safe_triangle(at(150.0, 60.0), &sub());
        assert_eq!(t[1], at(200.0, 40.0));
        assert_eq!(t[2], at(200.0, 240.0));
        let left = safe_triangle(at(420.0, 60.0), &sub());
        assert_eq!(left[1], at(360.0, 40.0));
        assert!(in_triangle(at(190.0, 120.0), t));
        assert!(in_triangle(at(200.0, 40.0), t));
        assert!(!in_triangle(at(140.0, 60.0), t));
        assert!(!in_triangle(at(190.0, 20.0), t));
    }

    #[test]
    fn arrows_wrap_and_home_end_jump() {
        assert_eq!(step(None, 4, MenuKey::Next), Some(0));
        assert_eq!(step(None, 4, MenuKey::Previous), Some(3));
        assert_eq!(step(Some(3), 4, MenuKey::Next), Some(0));
        assert_eq!(step(Some(0), 4, MenuKey::Previous), Some(3));
        assert_eq!(step(Some(2), 4, MenuKey::First), Some(0));
        assert_eq!(step(Some(1), 4, MenuKey::Last), Some(3));
        assert_eq!(step(Some(1), 4, MenuKey::Open), Some(1));
        assert_eq!(step(None, 0, MenuKey::Next), None);
    }

    #[test]
    fn every_menu_key_has_a_binding() {
        for key in [
            MenuKey::Next,
            MenuKey::Previous,
            MenuKey::First,
            MenuKey::Last,
            MenuKey::Open,
            MenuKey::Close,
            MenuKey::Choose,
            MenuKey::Dismiss,
        ] {
            assert!(KEYS.iter().any(|&(_, k)| k == key), "{key:?}");
        }
    }

    #[test]
    fn a_submenu_opens_only_after_the_hover_delay() {
        let mut aim = MenuAim::default();
        aim.moved(at(100.0, 60.0), Some(0), None, 0.0);
        assert_eq!(aim.tick(100.0), Some(OPEN_DELAY_MS));
        assert_eq!(aim.open, None);
        aim.moved(at(101.0, 61.0), Some(0), None, 120.0);
        aim.tick(OPEN_DELAY_MS);
        assert_eq!(aim.open, Some(0));
    }

    #[test]
    fn leaving_closes_after_the_delay_unless_the_pointer_returns() {
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(100.0, 400.0), None, None, 0.0);
        aim.tick(CLOSE_DELAY_MS - 1.0);
        assert_eq!(aim.open, Some(0));
        aim.moved(at(100.0, 60.0), Some(0), None, CLOSE_DELAY_MS - 1.0);
        assert_eq!(aim.tick(1000.0), None);
        assert_eq!(aim.open, Some(0));
        aim.moved(at(100.0, 400.0), None, None, 1000.0);
        aim.tick(1000.0 + CLOSE_DELAY_MS);
        assert_eq!(aim.open, None);
    }

    #[test]
    fn heading_for_the_submenu_across_another_item_keeps_it_open() {
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(150.0, 60.0), Some(0), Some(sub()), 0.0);
        aim.moved(at(170.0, 90.0), Some(1), Some(sub()), 20.0);
        aim.tick(20.0 + OPEN_DELAY_MS);
        assert_eq!(aim.open, Some(0));
        aim.entered_submenu();
        assert_eq!(aim.tick(5000.0), None);
        assert_eq!(aim.open, Some(0));
    }

    #[test]
    fn resting_on_the_way_switches_after_the_close_delay() {
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(150.0, 60.0), Some(0), Some(sub()), 0.0);
        aim.moved(at(170.0, 90.0), Some(1), Some(sub()), 20.0);
        aim.tick(20.0 + CLOSE_DELAY_MS);
        assert_eq!(aim.open, Some(1));
    }

    #[test]
    fn crossing_a_sibling_and_moving_on_drops_its_takeover() {
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(150.0, 60.0), Some(0), Some(sub()), 0.0);
        aim.moved(at(170.0, 90.0), Some(1), Some(sub()), 20.0);
        aim.moved(at(185.0, 110.0), None, Some(sub()), 310.0);
        aim.tick(320.0);
        assert_eq!(aim.open, Some(0));
        aim.tick(5000.0);
        assert_eq!(aim.open, Some(0));
    }

    #[test]
    fn a_new_trigger_entered_while_closing_still_opens() {
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(100.0, 400.0), None, None, 0.0);
        aim.moved(at(100.0, 120.0), Some(2), None, 200.0);
        aim.tick(300.0);
        assert_eq!(aim.open, Some(0));
        aim.tick(200.0 + OPEN_DELAY_MS);
        assert_eq!(aim.open, Some(2));
    }

    #[test]
    fn a_flat_triangle_holds_nothing() {
        let t = safe_triangle(at(200.0, 100.0), &sub());
        assert!(!in_triangle(at(200.0, 400.0), t));
        assert!(!in_triangle(at(200.0, 120.0), t));
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(200.0, 100.0), Some(0), Some(sub()), 0.0);
        aim.moved(at(200.0, 400.0), None, Some(sub()), 10.0);
        aim.tick(10.0 + CLOSE_DELAY_MS);
        assert_eq!(aim.open, None);
    }

    fn counts(path: &[usize]) -> usize {
        if path.is_empty() { 3 } else { 2 }
    }

    fn opens(path: &[usize]) -> bool {
        path == [1]
    }

    #[test]
    fn keys_open_a_submenu_and_close_it_back_to_its_item() {
        let mut focus = MenuFocus::opened();
        assert_eq!(focus.key(MenuKey::Next, counts, opens), MenuOutcome::Moved);
        assert_eq!(focus.key(MenuKey::Next, counts, opens), MenuOutcome::Moved);
        assert_eq!(focus.path(), &[Some(1)]);
        assert_eq!(focus.key(MenuKey::Open, counts, opens), MenuOutcome::Opened);
        assert_eq!(focus.path(), &[Some(1), Some(0)]);
        assert_eq!(
            focus.key(MenuKey::Previous, counts, opens),
            MenuOutcome::Moved
        );
        assert_eq!(focus.path(), &[Some(1), Some(1)]);
        assert_eq!(
            focus.key(MenuKey::Close, counts, opens),
            MenuOutcome::Closed
        );
        assert_eq!(focus.path(), &[Some(1)]);
        assert_eq!(focus.key(MenuKey::Close, counts, opens), MenuOutcome::Moved);
    }

    #[test]
    fn choosing_and_escape_close_every_level() {
        let mut focus = MenuFocus::opened();
        focus.key(MenuKey::Last, counts, opens);
        assert_eq!(focus.key(MenuKey::Open, counts, opens), MenuOutcome::Moved);
        assert_eq!(
            focus.key(MenuKey::Choose, counts, opens),
            MenuOutcome::Chosen(vec![2])
        );
        assert!(focus.path().is_empty());
        let mut focus = MenuFocus::opened();
        focus.key(MenuKey::Next, counts, opens);
        focus.key(MenuKey::Next, counts, opens);
        assert_eq!(
            focus.key(MenuKey::Choose, counts, opens),
            MenuOutcome::Opened
        );
        assert_eq!(
            focus.key(MenuKey::Choose, counts, opens),
            MenuOutcome::Chosen(vec![1, 0])
        );
        let mut focus = MenuFocus::opened();
        assert_eq!(
            focus.key(MenuKey::Choose, counts, opens),
            MenuOutcome::Moved
        );
        assert_eq!(
            focus.key(MenuKey::Dismiss, counts, opens),
            MenuOutcome::Dismissed
        );
        assert!(focus.path().is_empty());
    }

    #[test]
    fn levels_and_items_carry_menu_roles() {
        assert_eq!(MENU_ROLE, AccessibilityRole::Menu);
        assert_eq!(ITEM_ROLE, AccessibilityRole::Menuitem);
    }

    #[test]
    fn moving_away_from_the_submenu_switches_after_the_hover_delay() {
        let mut aim = MenuAim::default();
        aim.open_now(Some(0));
        aim.moved(at(150.0, 60.0), Some(0), Some(sub()), 0.0);
        aim.moved(at(120.0, 100.0), Some(2), Some(sub()), 20.0);
        aim.tick(20.0 + OPEN_DELAY_MS);
        assert_eq!(aim.open, Some(2));
    }
}
