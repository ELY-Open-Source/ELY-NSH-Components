//! Kanban: columns of cards; a card moves by drag, by mod+arrows, by its arrows on touch, or by assistive actions.

use nsh_base::theme;
use nsh_core::{AccessibilityActionDef, TransformKind, element::is_desktop, prelude::*};

use super::{
    glyph::Glyph,
    icon_button::{IconButtonVariant, icon_button},
    tokens::{LINE, RADIUS_LARGE, SPACE, SPACE_SMALL, Size, focus_ring},
    typography::{body, label, value},
};
use crate::{
    copy,
    headless::{
        board::{Shift, dropped, shifted},
        intent::{region, secondary},
        keys::bind_while,
        motion::{QUICK_MS, SETTLE_MS, animate, ease_out},
    },
};

/// One card of a [`Kanban`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct KanbanCard {
    /// Its key, reported in `onMove` and `onPress`.
    pub id: SharedString,
    /// What it says; also its screen-reader name.
    pub title: SharedString,
}

/// One column of a [`Kanban`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct KanbanColumn {
    /// Its uppercase name.
    pub title: SharedString,
    /// Its cards, top first.
    pub cards: Vec<KanbanCard>,
}

/// A card's new place.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct KanbanMove {
    /// The card's `id`.
    pub card: SharedString,
    /// The column it goes to, by index.
    pub column: u32,
    /// Its place in that column once moved, from 0.
    pub index: u32,
}

/// The look of a [`Kanban`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KanbanVariant {
    /// Cards with a 1px outline.
    #[default]
    Default,
    /// Cards on the muted ground, no outline.
    Filled,
}

/// The props of [`Kanban`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KanbanProps {
    /// What screen readers call the board.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The columns; the app owns them and hears `onMove`.
    #[prop(default)]
    pub columns: Prop<Vec<KanbanColumn>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<KanbanVariant>,
    /// Card padding: 12, 16 or 24 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No card moves or takes presses; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Kanban`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KanbanEvent {
    /// The user moved a card.
    Move(KanbanMove),
    /// A card was pressed (a tap, a click, or Return on it): its `id`.
    Press(SharedString),
}

const KEYS: &[(&str, Shift)] = &[
    ("mod+left", Shift::Left),
    ("mod+right", Shift::Right),
    ("mod+up", Shift::Up),
    ("mod+down", Shift::Down),
];

/// Card padding per step.
fn pad(size: Size) -> f32 {
    match size {
        Size::Small => 12.0,
        Size::Default => 16.0,
        Size::Large => 24.0,
    }
}

/// The announcement after a move.
pub fn moved(card: &str, column: &str) -> String {
    copy::KANBAN_MOVED
        .replace("{card}", card)
        .replace("{column}", column)
}

/// Columns side by side on a desktop, stacked on a phone; dragged cards follow the pointer on the UI thread.
#[component]
pub fn Kanban(props: KanbanProps, cx: Scope<KanbanEvent>) -> impl IntoElement {
    let desktop = is_desktop();
    let filled = props.variant.get_untracked() == KanbanVariant::Filled;
    let pitch = signal(0.0_f32);
    let places = signal(std::collections::HashMap::<SharedString, (f32, f32)>::new());
    // Per lane title (the lane's identity in `each`): its top in the board and its card stack's top in the lane.
    let tops = signal(std::collections::HashMap::<
        SharedString,
        (Option<f32>, Option<f32>),
    >::new());
    let follow = signal(None::<(SharedString, usize)>);
    let lens = move || {
        props
            .columns
            .with(|c| c.iter().map(|c| c.cards.len()).collect::<Vec<_>>())
    };
    let send = move |card: SharedString, (column, index): (usize, usize)| {
        let name = props.columns.with_untracked(|c| c[column].title.clone());
        let title = props.columns.with_untracked(|c| {
            c.iter()
                .flat_map(|c| c.cards.iter())
                .find(|k| k.id == card)
                .map(|k| k.title.clone())
                .unwrap_or_default()
        });
        announce_for_accessibility(moved(&title, &name));
        cx.emit(KanbanEvent::Move(KanbanMove {
            card,
            column: column as u32,
            index: index as u32,
        }));
    };
    let card = move |column: ReadSignal<usize>,
                     item: ReadSignal<KanbanCard>,
                     at: ReadSignal<usize>| {
        let focused = signal(false);
        let me = element_ref();
        let dx = animated_value(0.0);
        let dy = animated_value(0.0);
        let step = move |shift: Shift| {
            if props.disabled.get_untracked() {
                return;
            }
            if let Some(to) = shifted(&lens(), column.get_untracked(), at.get_untracked(), shift) {
                follow.set(Some((item.get_untracked().id, to.0)));
                send(item.get_untracked().id, to);
            }
        };
        bind_while(move || focused.get(), KEYS, step);
        let arrow = move |glyph: Glyph, shift: Shift, name: &'static str| {
            icon_button()
                .glyph(glyph)
                .label(SharedString::from(name))
                .variant(IconButtonVariant::Default)
                .size(Size::Small)
                .disabled(move || {
                    props.disabled.get()
                        || shifted(&lens(), column.get(), at.get(), shift).is_none()
                })
                .on_press(move || step(shift))
        };
        let face = view()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .p(move || px(pad(props.size.get())))
            .rounded(RADIUS_LARGE)
            .bg(move || {
                if filled {
                    theme().muted
                } else {
                    theme().background
                }
            })
            .border(if filled { px(0.0) } else { LINE })
            .border_color(move || theme().border)
            .role(AccessibilityRole::Button)
            .focusable(move || !props.disabled.get())
            .label(move || item.get().title)
            .accessibility_state(move || AccessibilityState {
                disabled: props.disabled.get(),
                ..Default::default()
            })
            .accessibility_actions(vec![
                AccessibilityActionDef {
                    name: "move_left".into(),
                    label: Some(copy::KANBAN_MOVE_LEFT.into()),
                },
                AccessibilityActionDef {
                    name: "move_right".into(),
                    label: Some(copy::KANBAN_MOVE_RIGHT.into()),
                },
            ])
            .on_accessibility_action(move |name: &str| match name {
                "move_left" => step(Shift::Left),
                "move_right" => step(Shift::Right),
                _ => {}
            })
            .on_press(move || {
                if !props.disabled.get_untracked() {
                    cx.emit(KanbanEvent::Press(item.get_untracked().id));
                }
            })
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .focus(focus_ring)
            .style_when(move || props.disabled.get(), |s| s.opacity(0.5))
            .transition_opacity()
            .duration(QUICK_MS)
            .element_ref(&me)
            .on_layout(move |b: &Bounds<Points>| {
                let mine = (item.get_untracked().id, column.get_untracked());
                if follow.with_untracked(|f| f.as_ref() == Some(&mine)) {
                    follow.set(None);
                    me.focus();
                    me.set_accessibility_focus();
                }
                let place = (b.origin.y.0, b.size.height.0);
                places.update(|p| {
                    p.insert(item.get_untracked().id, place);
                })
            })
            .child(
                body(move || item.get().title)
                    .text_color(move || theme().foreground)
                    .flex_1(),
            );
        if desktop {
            face.relative()
                .bind_transform(TransformKind::TranslateX, &dx)
                .bind_transform(TransformKind::TranslateY, &dy)
                .pan_values(Some(&dx), Some(&dy))
                .on_pan_end(move |e: &PanEvent| {
                    let at_end = (e.value_x.unwrap_or(0.0), e.value_y.unwrap_or(0.0));
                    let landed = (!e.cancelled && !props.disabled.get_untracked())
                        .then(|| {
                            let measured = props.columns.with_untracked(|cols| {
                                places.with_untracked(|p| {
                                    tops.with_untracked(|t| {
                                        cols.iter()
                                            .map(|c| match t.get(&c.title) {
                                                Some((Some(lane), Some(stack))) => c
                                                    .cards
                                                    .iter()
                                                    .filter_map(|k| p.get(&k.id).map(|(y, h)| (y + lane + stack, *h)))
                                                    .collect::<Vec<_>>(),
                                                _ => Vec::new(),
                                            })
                                            .collect::<Vec<_>>()
                                    })
                                })
                            });
                            if measured.iter().zip(lens()).any(|(m, n)| m.len() != n) {
                                log::error!(target: "ely_nsh::kanban", "a drop before every card was measured");
                                return None;
                            }
                            dropped(
                                &measured,
                                column.get_untracked(),
                                at.get_untracked(),
                                at_end,
                                pitch.get_untracked(),
                            )
                        })
                        .flatten();
                    animate(dx, 0.0, SETTLE_MS, ease_out());
                    animate(dy, 0.0, SETTLE_MS, ease_out());
                    if let Some(to) = landed {
                        send(item.get_untracked().id, to);
                    }
                })
        } else {
            region(face).child(secondary(
                view()
                    .flex_row()
                    .child(arrow(
                        Glyph::ChevronLeft,
                        Shift::Left,
                        copy::KANBAN_MOVE_LEFT,
                    ))
                    .child(arrow(
                        Glyph::ChevronRight,
                        Shift::Right,
                        copy::KANBAN_MOVE_RIGHT,
                    )),
                || false,
            ))
        }
    };
    let column = move |col: ReadSignal<KanbanColumn>, c: ReadSignal<usize>| {
        let head = view()
            .flex_row()
            .items_baseline()
            .gap(px(8.0))
            .child(label(move || col.get().title).flex_1().min_w_0())
            .child(
                value(move || col.get().cards.len().to_string())
                    .text_color(move || theme().muted_foreground),
            );
        let cards = view()
            .flex_col()
            .gap(SPACE_SMALL)
            .on_layout(move |b: &Bounds<Points>| {
                tops.update(|t| {
                    t.entry(col.get_untracked().title).or_default().1 = Some(b.origin.y.0)
                })
            })
            .child(each(
                move || col.get().cards,
                |k| k.id.clone(),
                move |k, i| card(c, k, i),
            ));
        let lane = view()
            .flex_col()
            .gap(SPACE_SMALL)
            .on_layout(move |b: &Bounds<Points>| {
                tops.update(|t| {
                    t.entry(col.get_untracked().title).or_default().0 = Some(b.origin.y.0)
                })
            })
            .role(AccessibilityRole::Group)
            .label(move || col.get().title)
            .child(head)
            .child(cards);
        if desktop {
            lane.flex_1()
                .min_w_0()
                .on_layout(move |b: &Bounds<Points>| {
                    tops.update(|t| {
                        t.entry(col.get_untracked().title).or_default().0 = Some(b.origin.y.0)
                    });
                    let w = b.size.width.0 + SPACE.0;
                    if (pitch.get_untracked() - w).abs() > 0.5 {
                        pitch.set(w);
                    }
                })
        } else {
            lane
        }
    };
    let board = view()
        .gap(SPACE)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(each(
            move || props.columns.get(),
            |c| c.title.clone(),
            column,
        ));
    if desktop {
        board.flex_row().items_start()
    } else {
        board.flex_col()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_announcement_names_the_card_and_its_column() {
        let said = moved("Bass bounce", "Done");
        assert!(said.contains("Bass bounce") && said.contains("Done"));
    }
}
