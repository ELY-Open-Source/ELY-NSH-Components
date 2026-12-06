//! One Tab stop for a virtual list: arrows, Page Up/Down, Home and End move the active row and bring it into view; Return and Space press it.

use std::ops::Range;

use nsh_core::prelude::*;

use crate::headless::{
    keys::bind_while,
    roving::{Step, served_row, stepped},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Key {
    Step(Step),
    Press,
}

const DOWN: &[(&str, Key)] = &[
    ("up", Key::Step(Step::Up)),
    ("down", Key::Step(Step::Down)),
    ("pageup", Key::Step(Step::PageUp)),
    ("pagedown", Key::Step(Step::PageDown)),
    ("home", Key::Step(Step::Home)),
    ("end", Key::Step(Step::End)),
    ("enter", Key::Press),
    ("space", Key::Press),
];

const ACROSS: &[(&str, Key)] = &[
    ("left", Key::Step(Step::Up)),
    ("right", Key::Step(Step::Down)),
    ("home", Key::Step(Step::Home)),
    ("end", Key::Step(Step::End)),
    ("enter", Key::Press),
    ("space", Key::Press),
];

/// The active row of a virtual list, whether the list holds the focus, the list it scrolls, and the rows the app has served.
#[derive(Clone, Copy)]
pub struct Roving<S> {
    pub active: Signal<u32>,
    focused: Signal<bool>,
    pub list: ElementRef,
    visible: Signal<Option<(usize, usize)>>,
    served: S,
}

impl<S: Fn() -> Range<u32> + Copy + 'static> Roving<S> {
    /// Binds the keys of a vertical list while it holds the focus; `count` is the rows in all, `served` the rows the app has given, `press` runs on the active one when it is served.
    pub fn new(
        count: impl Fn() -> u32 + 'static,
        served: S,
        press: impl Fn(u32) + 'static,
    ) -> Self {
        Self::with(DOWN, count, served, press)
    }

    /// [`Self::new`] for a horizontal list: Left and Right step.
    pub fn across(
        count: impl Fn() -> u32 + 'static,
        served: S,
        press: impl Fn(u32) + 'static,
    ) -> Self {
        Self::with(ACROSS, count, served, press)
    }

    fn with(
        keys: &'static [(&'static str, Key)],
        count: impl Fn() -> u32 + 'static,
        served: S,
        press: impl Fn(u32) + 'static,
    ) -> Self {
        let r = Roving {
            active: signal(0),
            focused: signal(false),
            list: element_ref(),
            visible: signal(None),
            served,
        };
        bind_while(
            move || r.focused.get(),
            keys,
            move |k| match k {
                Key::Press => {
                    let at = r.active.get_untracked();
                    if untracked(served).contains(&at) {
                        press(at)
                    }
                }
                Key::Step(s) => {
                    let page = r.visible.get_untracked().map_or(1, |(f, l)| (l - f) as u32);
                    let to = stepped(r.active.get_untracked(), untracked(&count), s, page);
                    r.active.set(to);
                    r.reveal(to);
                }
            },
        );
        r
    }

    /// The active row, held below `count`; none without rows.
    pub fn current(&self, count: u32) -> Option<u32> {
        (count > 0).then(|| self.active.get_untracked().min(count - 1))
    }

    /// Whether the list holds the focus.
    pub fn holds(&self) -> bool {
        self.focused.get()
    }

    /// Whether row `i` shows as the active one: the list holds the focus and the row is active.
    pub fn on(&self, i: u32) -> bool {
        self.focused.get() && self.active.get() == i
    }

    /// Whether row `i` sits in the middle third of the rows in view, where a scroll brings a row's actions out.
    pub fn near(&self, i: u32) -> bool {
        self.visible.get().is_some_and(|(first, last)| {
            let third = (last - first + 1) / 3;
            (first + third..=last - third).contains(&(i as usize))
        })
    }

    /// The list took or lost the focus; taking it, the active row moves to a served row, in view when one is.
    pub fn focus(&self, on: bool) {
        self.focused.set(on);
        if on {
            self.settle();
        }
    }

    /// Records the rows wholly in view; the list's `on_viewable_items_change` calls it. A scroll that takes the active row out of view while the list holds the focus brings the active row along.
    pub fn viewable(&self, v: &ViewableItems) {
        self.visible.set(v.viewable);
        if self.focused.get_untracked() {
            self.settle();
        }
    }

    fn settle(&self) {
        let view = self
            .visible
            .get_untracked()
            .map(|(f, l)| f as u32..l as u32 + 1);
        let at = self.active.get_untracked();
        let to = served_row(at, view, untracked(self.served));
        if to != at {
            self.active.set(to);
            self.reveal(to);
        }
    }

    fn reveal(&self, row: u32) {
        let at = match self.visible.get_untracked() {
            Some((first, last)) if (first..=last).contains(&(row as usize)) => return,
            Some((first, _)) if (row as usize) < first => Percentage(0.0),
            Some(_) => Percentage(1.0),
            None => Percentage(0.0),
        };
        self.list.scroll_to_index(row, at, px(0.0), false);
    }
}
