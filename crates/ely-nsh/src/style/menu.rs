//! Menu: NSH's menu (a popup on desktops, a sheet on touch screens) whose desktop submenus follow the pointer's aim: open and close delays and the safe triangle.

use std::{rc::Rc, time::Duration};

use nsh_base::theme;
use nsh_core::{AccessibilityActionDef, element::is_desktop, prelude::*};

use super::{
    adapt::touch_height,
    button::{ButtonVariant, button},
    glyph::{Glyph, paint},
    icon_button::{IconButtonVariant, icon_button},
    menu_item::metrics,
    resolve,
    tokens::{FONT_MONO, FONT_SANS, RADIUS, Size, WEIGHT_BODY, focus_inset, focus_ring},
};
use crate::{
    alias, copy,
    headless::{
        keys::bind_while,
        menu::{KEYS, MenuAim, MenuKey, step_enabled},
        motion::QUICK_MS,
    },
};

/// One entry of a [`Menu`]: entries whose `parent` is another's `id` form that one's submenu.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct MenuEntry {
    /// What a choice reports.
    pub id: SharedString,
    /// The row's text; also what screen readers say.
    pub label: SharedString,
    /// The keys shown at the right, in mono; empty shows none.
    pub shortcut: SharedString,
    /// The entry whose submenu it is in; empty: the menu itself.
    pub parent: SharedString,
    /// It cannot be chosen.
    pub disabled: bool,
}

/// The entries directly under `parent`, in their order.
pub fn under(items: &[MenuEntry], parent: &str) -> Vec<MenuEntry> {
    items
        .iter()
        .filter(|e| e.parent == parent)
        .cloned()
        .collect()
}

/// The entries under `id` at any depth, in their order, its own submenu's entries lifted to the top.
pub fn subtree(items: &[MenuEntry], id: &str) -> Vec<MenuEntry> {
    let mut inside: Vec<SharedString> = vec![SharedString::from(id.to_string())];
    let mut grew = true;
    while grew {
        grew = false;
        for e in items {
            if inside.contains(&e.parent) && !inside.contains(&e.id) {
                inside.push(e.id.clone());
                grew = true;
            }
        }
    }
    items
        .iter()
        .filter(|e| inside.contains(&e.parent))
        .map(|e| MenuEntry {
            parent: if e.parent == id {
                SharedString::default()
            } else {
                e.parent.clone()
            },
            ..e.clone()
        })
        .collect()
}

/// Whether `id` opens a submenu.
pub fn opens(items: &[MenuEntry], id: &str) -> bool {
    !id.is_empty() && items.iter().any(|e| e.parent == id)
}

/// What opens a [`Menu`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MenuVariant {
    /// A hairline button with the label.
    #[default]
    Default,
    /// A hairline button with the label and a chevron.
    Dropdown,
    /// The secondary click (desktops) or a held finger (touch screens) on what it holds.
    Context,
    /// A three-line button; the label is its screen-reader name.
    Hamburger,
    /// The label alone, no frame until hovered: a menu of a MenuBar.
    Bar,
}

/// The props of [`Menu`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct MenuProps {
    /// The trigger's text, or the hamburger's screen-reader name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The entries; submenus by `parent`.
    #[prop(default)]
    pub items: Prop<Vec<MenuEntry>>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<MenuVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// It does not open.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Context: the area the secondary click or held finger opens it on.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of [`Menu`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MenuEvent {
    /// An entry was chosen: its `id`.
    Select(SharedString),
}

/// The menu keys a level binds; Return and Space press the focused row itself, Escape is the popup's.
const MOVES: &[(&str, MenuKey)] = KEYS.split_at(6).0;

pub(super) const POPUP: &str = "p-1 border bg-popover border-border rounded-lg min-w-[200px]";

/// What a level of open menus shares: the entries, the size and how a choice reports.
#[derive(Clone)]
struct Levels {
    items: Rc<Vec<MenuEntry>>,
    size: Size,
    chosen: Rc<dyn Fn(SharedString)>,
    /// The aims of the levels above, outermost first.
    chain: Rc<Vec<Aim>>,
}

/// One row: the label, the shortcut in mono, a chevron when it opens a submenu.
pub(super) fn row(entry: &MenuEntry, size: Size, submenu: bool) -> Vec<AnyElement> {
    let (_, _, text_size) = metrics(size);
    let chevron = when(
        move || submenu,
        move || {
            canvas(move || paint(Glyph::ChevronRight, 16.0, resolve(theme().muted_foreground)))
                .size(px(16.0))
        },
    );
    vec![
        text(entry.label.clone())
            .flex_1()
            .font_family(FONT_SANS.family)
            .font_weight(WEIGHT_BODY)
            .text_size(px(text_size))
            .text_color(move || theme().foreground)
            .into_element(),
        text(entry.shortcut.clone())
            .font_family(FONT_MONO.family)
            .text_size(px(text_size - 2.0))
            .text_color(move || theme().muted_foreground)
            .into_element(),
        chevron.into_element(),
    ]
}

/// NSH's menu item, drawn as the library's rows.
pub(super) fn item(entry: &MenuEntry, size: Size) -> nsh_base::MenuItemElement {
    let (height, pad, _) = metrics(size);
    nsh_base::menu_item()
        .disabled(entry.disabled)
        .accessibility_label(Some(entry.label.clone()))
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .h(px(touch_height(height)))
        .px(px(pad))
        .rounded(RADIUS)
        .opacity(if entry.disabled { 0.4_f32 } else { 1.0 })
        .transition_colors()
        .duration(QUICK_MS)
        .hover(|s| s.bg(move || theme().muted))
        .focus(|s| focus_inset(s.bg(move || theme().muted), theme().ring))
}

/// Touch screens: NSH's sheet, whose submenus replace the rows with a back row first.
fn sheet_level(levels: Levels, parent: SharedString) -> AnyElement {
    let rows = under(&levels.items, &parent);
    rows.into_iter()
        .map(|entry| {
            if opens(&levels.items, &entry.id) {
                let back = item(
                    &MenuEntry {
                        label: copy::NAV_BACK.into(),
                        ..Default::default()
                    },
                    levels.size,
                )
                .close_on_select(false)
                .child(
                    canvas(move || paint(Glyph::ChevronLeft, 16.0, resolve(theme().foreground)))
                        .size(px(16.0)),
                )
                .children(row(
                    &MenuEntry {
                        label: copy::NAV_BACK.into(),
                        ..Default::default()
                    },
                    levels.size,
                    false,
                ));
                nsh_base::submenu()
                    .disabled(entry.disabled)
                    .trigger(
                        item(&entry, levels.size)
                            .close_on_select(false)
                            .children(row(&entry, levels.size, true)),
                    )
                    .back(back)
                    .child(sheet_level(levels.clone(), entry.id.clone()))
                    .into_element()
            } else {
                let chosen = levels.chosen.clone();
                let id = entry.id.clone();
                item(&entry, levels.size)
                    .on_select(move || chosen(id.clone()))
                    .children(row(&entry, levels.size, false))
                    .into_element()
            }
        })
        .collect::<Vec<_>>()
        .into_iter()
        .fold(view().flex_col(), |v, e| v.child(e))
        .into_element()
}

thread_local! {
    static ORIGIN: nsh_core::time::Instant = nsh_core::time::now();
}

/// Milliseconds on the engine's monotonic clock.
fn clock_ms() -> f64 {
    ORIGIN.with(|o| nsh_core::time::now().duration_since(*o).as_secs_f64() * 1000.0)
}

/// One level's aim and the time its single timer is set for.
#[derive(Clone, Copy)]
struct Aim {
    state: Signal<MenuAim>,
    due: Signal<Option<f64>>,
}

impl Aim {
    fn new() -> Self {
        Aim {
            state: signal(MenuAim::default()),
            due: signal(None),
        }
    }

    /// Fires what is due and keeps one timer for the next deadline.
    fn schedule(self) {
        let now = clock_ms();
        let mut next = None;
        self.state.update(|a| next = a.tick(now));
        let Some(at) = next else {
            self.due.set(None);
            return;
        };
        if self.due.get_untracked().is_some_and(|d| d <= at) {
            return;
        }
        self.due.set(Some(at));
        set_timeout(
            Duration::from_millis((at - now).max(0.0).ceil() as u64),
            move || {
                if self.due.try_get() == Some(Some(at)) {
                    self.due.set(None);
                    self.schedule();
                }
            },
        );
    }

    /// The pointer left this level's surfaces at `at`: its open submenu closes after the delay.
    fn left(self, at: Point<Points>) {
        self.state.update(|a| a.moved(at, None, None, clock_ms()));
        self.schedule();
    }

    /// The pointer moved; `over` is the opener row under it.
    fn moved(
        self,
        at: Point<Points>,
        over: Option<usize>,
        sub: Signal<Option<(usize, Bounds<Points>)>>,
    ) {
        let open = self.state.with_untracked(|a| a.open);
        let frame = sub
            .get_untracked()
            .filter(|(k, _)| Some(*k) == open)
            .map(|(_, b)| b);
        self.state.update(|a| a.moved(at, over, frame, clock_ms()));
        self.schedule();
    }
}

/// Desktops: one popup level. The pointer's aim picks the open submenu; the arrows, Right and Left move the keyboard focus through the levels.
fn popup_level(
    levels: Levels,
    parent: SharedString,
    edges: ElementRef,
    want: Signal<bool>,
    leave: Option<Rc<dyn Fn()>>,
) -> AnyElement {
    let rows = under(&levels.items, &parent);
    let count = rows.len();
    let aim = Aim::new();
    let sub = signal(None::<(usize, Bounds<Points>)>);
    let focused = signal(None::<usize>);
    let refs: Rc<Vec<ElementRef>> = Rc::new((0..count).map(|_| element_ref()).collect());
    let opener: Rc<Vec<bool>> = Rc::new(rows.iter().map(|e| opens(&levels.items, &e.id)).collect());
    let enabled: Rc<Vec<bool>> = Rc::new(rows.iter().map(|e| !e.disabled).collect());
    let wants: Rc<Vec<Signal<bool>>> = Rc::new((0..count).map(|_| signal(false)).collect());
    let lead = step_enabled(None, &enabled, MenuKey::First);
    let ready = Rc::new(std::cell::Cell::new(false));
    {
        let (refs, ready) = (refs.clone(), ready.clone());
        effect(move || {
            if want.get() && ready.get() {
                want.set(false);
                if let Some(i) = lead {
                    refs[i].focus();
                }
            }
        });
    }
    let keys = {
        let (refs, opener, enabled, wants) =
            (refs.clone(), opener.clone(), enabled.clone(), wants.clone());
        move |key: MenuKey| {
            let at = focused.get_untracked();
            match key {
                MenuKey::Open => {
                    if let Some(i) = at.filter(|&i| opener[i] && enabled[i]) {
                        wants[i].set(true);
                        aim.state.update(|a| a.open_now(Some(i)));
                    }
                }
                MenuKey::Close => {
                    if let Some(leave) = &leave {
                        leave();
                    }
                }
                MenuKey::Next | MenuKey::Previous | MenuKey::First | MenuKey::Last => {
                    if let Some(i) = step_enabled(at, &enabled, key) {
                        refs[i].focus();
                    }
                }
                MenuKey::Choose | MenuKey::Dismiss => {
                    unreachable!("Return, Space and Escape are not bound")
                }
            }
        }
    };
    bind_while(move || focused.get().is_some(), MOVES, keys);
    rows.into_iter()
        .enumerate()
        .map(|(i, entry)| {
            let me = refs[i];
            let disabled = entry.disabled;
            // Only an enabled opener takes the aim; plain and disabled rows count as off the openers.
            let target = (opener[i] && !disabled).then_some(i);
            let size = levels.size;
            let face = {
                let entry = entry.clone();
                move || item(&entry, size).element_ref(&me)
            };
            let wrap = element_ref();
            wrap.on_focus_in(move || focused.set(Some(i)));
            wrap.on_focus_out(move || focused.set(None));
            let ready = ready.clone();
            let aimed = view()
                .element_ref(&wrap)
                .on_layout(move |_: &Bounds<Points>| {
                    if lead == Some(i) {
                        ready.set(true);
                        if want.get_untracked() {
                            want.set(false);
                            me.focus();
                        }
                    }
                })
                .on_mouse_move(move |e: &MouseEvent| aim.moved(e.page_position, target, sub))
                .on_mouse_leave(move |e: &MouseEvent| aim.moved(e.page_position, None, sub));
            if !opener[i] {
                let chosen = levels.chosen.clone();
                let id = entry.id.clone();
                return aimed
                    .child(face().on_select(move || chosen(id.clone())).children(row(
                        &entry,
                        levels.size,
                        false,
                    )))
                    .into_element();
            }
            let popup = element_ref();
            let mut inner = levels.clone();
            inner.chain = Rc::new(levels.chain.iter().copied().chain([aim]).collect());
            let chain = inner.chain.clone();
            let id = entry.id.clone();
            let back: Rc<dyn Fn()> = Rc::new(move || {
                aim.state.update(|a| a.open_now(None));
                me.focus();
            });
            let open = move || !disabled && aim.state.with(|a| a.open == Some(i));
            let (height, pad, _) = metrics(levels.size);
            let child_want = wants[i];
            aimed
                .child(
                    view()
                        .element_ref(&me)
                        .role(AccessibilityRole::Menuitem)
                        .label(entry.label.clone())
                        .focusable(!disabled)
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(open()),
                            disabled,
                            ..Default::default()
                        })
                        .on_press(move || {
                            if !disabled {
                                child_want.set(true);
                                aim.state.update(|a| a.open_now(Some(i)));
                            }
                        })
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .h(px(touch_height(height)))
                        .px(px(pad))
                        .rounded(RADIUS)
                        .opacity(if disabled { 0.4_f32 } else { 1.0 })
                        .bg(move || {
                            if open() {
                                theme().muted
                            } else {
                                theme().popover
                            }
                        })
                        .transition_colors()
                        .duration(QUICK_MS)
                        .hover(|s| s.bg(move || theme().muted))
                        .focus(|s| focus_inset(s.bg(move || theme().muted), theme().ring))
                        .children(row(&entry, levels.size, true)),
                )
                .child(when(open, move || {
                    let (inner, id, back, chain) =
                        (inner.clone(), id.clone(), back.clone(), chain.clone());
                    overlay()
                        .anchor_beside(&me, &edges)
                        .placement(Placement::Right)
                        .align(Align::Start)
                        .offset(px(4.0))
                        .role(AccessibilityRole::Menu)
                        .element_ref(&popup)
                        .on_position(move |p: &OverlayPosition| sub.set(Some((i, p.bounds))))
                        .on_cancel({
                            let back = back.clone();
                            move || back()
                        })
                        .child(
                            view()
                                .flex_col()
                                .p_1()
                                .min_w(px(200.0))
                                .rounded(px(8.0))
                                .border_1()
                                .border_color(move || theme().border)
                                .bg(move || theme().popover)
                                // Entering any submenu cancels closing at every level above it; leaving it starts closing at all of them.
                                .on_mouse_enter({
                                    let chain = chain.clone();
                                    move |_: &MouseEvent| {
                                        for a in chain.iter() {
                                            a.state.update(|a| a.entered_submenu());
                                        }
                                    }
                                })
                                .on_mouse_leave(move |e: &MouseEvent| {
                                    for a in chain.iter() {
                                        a.left(e.page_position);
                                    }
                                })
                                .child(popup_level(inner, id, popup, child_want, Some(back))),
                        )
                }))
                .into_element()
        })
        .collect::<Vec<_>>()
        .into_iter()
        .fold(view().flex_col(), |v, e| v.child(e))
        .into_element()
}

/// A menu of entries: a popup on desktops whose submenus open after 150 ms of rest, close 300 ms after the pointer leaves, and stay open while the pointer heads for them; a sheet on touch screens.
#[component]
pub fn Menu(props: MenuProps, cx: Scope<MenuEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let variant = props.variant.get_untracked();
    let edges = element_ref();
    let content = move || {
        let levels = Levels {
            items: Rc::new(props.items.get()),
            size: props.size.get_untracked(),
            chosen: Rc::new(move |id| cx.emit(MenuEvent::Select(id))),
            chain: Rc::new(Vec::new()),
        };
        if desktop {
            view()
                .element_ref(&edges)
                .flex_col()
                .child(popup_level(
                    levels,
                    SharedString::default(),
                    edges,
                    signal(true),
                    None,
                ))
                .into_element()
        } else {
            sheet_level(levels, SharedString::default())
        }
    };
    let trigger = match variant {
        MenuVariant::Default | MenuVariant::Dropdown | MenuVariant::Bar => button()
            .label(props.label)
            .variant(if variant == MenuVariant::Bar {
                ButtonVariant::Ghost
            } else {
                ButtonVariant::Default
            })
            .size(props.size)
            .disabled(props.disabled)
            .child(when(
                move || variant == MenuVariant::Dropdown,
                move || {
                    canvas(move || paint(Glyph::ChevronDown, 16.0, resolve(theme().foreground)))
                        .size(px(16.0))
                },
            ))
            .into_element(),
        MenuVariant::Hamburger => icon_button()
            .glyph(Glyph::Menu)
            .label(move || {
                let l = props.label.get();
                if l.is_empty() {
                    SharedString::from(copy::NAV_MENU)
                } else {
                    l
                }
            })
            .variant(IconButtonVariant::Default)
            .size(props.size)
            .disabled(props.disabled)
            .into_element(),
        MenuVariant::Context => view().child(props.children).into_element(),
    };
    if variant == MenuVariant::Context {
        // NSH's ContextMenu opens only from the pointer; Shift+F10 and the screen reader's action open the same entries under the area.
        let keyed = signal(false);
        let focused = signal(false);
        let open = move || {
            if !props.disabled.get_untracked() {
                keyed.set(true)
            }
        };
        bind_while(move || focused.get(), &[("shift+f10", ())], move |_| open());
        let area = view()
            .focusable(move || desktop && !props.disabled.get())
            .role(AccessibilityRole::Group)
            .label(props.label)
            .accessibility_actions(vec![AccessibilityActionDef {
                name: "show_menu".into(),
                label: Some(copy::NAV_MENU.into()),
            }])
            .on_accessibility_action(move |name: &str| {
                if name == "show_menu" {
                    open()
                }
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .focus(focus_ring)
            .child(trigger);
        let keyboard = nsh_base::menu()
            .open(move || Some(keyed.get()))
            .on_open_change(move |event: &nsh_base::MenuEvent| {
                if let nsh_base::MenuEvent::OpenChange(false, _) = event {
                    keyed.set(false);
                }
            })
            .placement(Placement::Bottom)
            .align(Align::Start)
            .offset(px(4.0))
            .popup_class(Some(SharedString::from(POPUP)))
            .trigger(area)
            .child(dynamic(content));
        return nsh_base::context_menu()
            .disabled(props.disabled)
            .popup_class(Some(SharedString::from(POPUP)))
            .trigger(keyboard)
            .child(dynamic(content))
            .into_element();
    }
    nsh_base::menu()
        .placement(Placement::Bottom)
        .align(Align::Start)
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(POPUP)))
        .trigger(trigger)
        .child(dynamic(content))
        .into_element()
}

alias!(
    Menu,
    MenuVariant::Dropdown,
    #[doc = "A menu under a button with a chevron."]
    DropdownMenu
);
alias!(
    Menu,
    MenuVariant::Context,
    #[doc = "A menu the secondary click or a held finger opens on an area."]
    ContextMenu
);
alias!(
    Menu,
    MenuVariant::Hamburger,
    #[doc = "A menu under a three-line button."]
    HamburgerMenu
);

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &'static str, parent: &'static str) -> MenuEntry {
        MenuEntry {
            id: id.into(),
            label: id.into(),
            parent: parent.into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_level_binds_the_moves_only() {
        assert_eq!(MOVES.len(), 6);
        assert!(
            MOVES
                .iter()
                .all(|(_, k)| !matches!(k, MenuKey::Choose | MenuKey::Dismiss))
        );
    }

    #[test]
    fn submenus_come_from_parents() {
        let items = vec![
            entry("a", ""),
            entry("b", ""),
            entry("b1", "b"),
            entry("b2", "b"),
        ];
        assert_eq!(under(&items, "").len(), 2);
        assert_eq!(
            under(&items, "b")
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["b1", "b2"]
        );
        assert!(opens(&items, "b"));
        assert!(!opens(&items, "a"));
        assert!(!opens(&items, ""));
    }

    #[test]
    fn a_subtree_lifts_its_entries_to_the_top() {
        let items = vec![
            entry("f", ""),
            entry("o", "f"),
            entry("r", "f"),
            entry("r1", "r"),
            entry("e", ""),
        ];
        let sub = subtree(&items, "f");
        let pairs: Vec<(&str, &str)> = sub
            .iter()
            .map(|e| (e.id.as_str(), e.parent.as_str()))
            .collect();
        assert_eq!(pairs, [("o", ""), ("r", ""), ("r1", "r")]);
    }
}
