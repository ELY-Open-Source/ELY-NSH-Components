//! QueryBuilder: conditions of a field, an operator and a value, matched all or any; rows add and remove.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    glyph::Glyph,
    icon_button::icon_button,
    segmented_control::segmented_control,
    select::select,
    text_field::text_field,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};
use crate::copy;
use crate::headless::{
    form::{remove_row, set_cell},
    intent::{region, secondary},
};

/// How the conditions combine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QueryMatch {
    /// Every condition holds.
    #[default]
    All,
    /// At least one holds.
    Any,
}

/// The props of [`QueryBuilder`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct QueryBuilderProps {
    /// The uppercase label above the conditions.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The fields a condition can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// The conditions, three cells each: field, operator key (`equals`, `not_equals`, `contains`, `greater`, `less`), value.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// How the conditions combine.
    #[prop(default)]
    pub mode: Prop<QueryMatch>,
    /// The controls' size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Nothing takes input.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`QueryBuilder`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QueryBuilderEvent {
    /// A condition changed, or one was added or removed: every cell.
    Change(Vec<SharedString>),
    /// All or any was chosen.
    #[args(mode)]
    Mode(QueryMatch),
}

/// The operators: their keys and what they show.
pub(crate) const OPERATORS: [(&str, &str); 5] = [
    ("equals", copy::QUERY_OP_EQUALS),
    ("not_equals", copy::QUERY_OP_NOT_EQUALS),
    ("contains", copy::QUERY_OP_CONTAINS),
    ("greater", copy::QUERY_OP_GREATER),
    ("less", copy::QUERY_OP_LESS),
];

fn shown(key: &str) -> SharedString {
    OPERATORS
        .iter()
        .find(|o| o.0 == key)
        .map_or("", |o| o.1)
        .into()
}

fn key(shown: &str) -> SharedString {
    OPERATORS
        .iter()
        .find(|o| o.1 == shown)
        .map_or("equals", |o| o.0)
        .into()
}

/// `value` with one condition added: the first field, `equals`, no value.
pub(crate) fn added(value: &[SharedString], fields: &[SharedString]) -> Vec<SharedString> {
    let mut next = value.to_vec();
    next.extend([
        fields.first().cloned().unwrap_or_default(),
        "equals".into(),
        SharedString::default(),
    ]);
    next
}

/// Each condition's remove shows by intent; the match choice shows from two conditions on.
#[component]
pub fn QueryBuilder(props: QueryBuilderProps, cx: Scope<QueryBuilderEvent>) -> impl IntoElement {
    let cell = move |at: usize, c: usize| {
        props
            .value
            .with(|v| v.get(at * 3 + c).cloned().unwrap_or_default())
    };
    let set = move |at: usize, c: usize, to: SharedString| {
        let now = props.value.get_untracked();
        cx.emit(QueryBuilderEvent::Change(set_cell(&now, 3, at, c, to)));
    };
    let row = move |at: ReadSignal<usize>, _: ReadSignal<usize>| {
        let at = at.get_untracked();
        region(
            view()
                .flex_row()
                .flex_wrap()
                .items_end()
                .gap(SPACE_SMALL)
                .child(
                    view().flex_1().min_w(px(120.0)).child(
                        select()
                            .label(SharedString::from(copy::QUERY_FIELD))
                            .options(props.fields)
                            .value(move || cell(at, 0))
                            .size(props.size)
                            .disabled(props.disabled)
                            .on_change(move |f: &SharedString| set(at, 0, f.clone())),
                    ),
                )
                .child(
                    view().flex_1().min_w(px(120.0)).child(
                        select()
                            .label(SharedString::from(copy::QUERY_OPERATOR))
                            .options(
                                OPERATORS
                                    .iter()
                                    .map(|o| SharedString::from(o.1))
                                    .collect::<Vec<_>>(),
                            )
                            .value(move || shown(&cell(at, 1)))
                            .size(props.size)
                            .disabled(props.disabled)
                            .on_change(move |o: &SharedString| set(at, 1, key(o))),
                    ),
                )
                .child(
                    view().flex_1().min_w(px(120.0)).child(
                        text_field()
                            .label(SharedString::from(copy::QUERY_VALUE))
                            .value(move || cell(at, 2))
                            .size(props.size)
                            .disabled(props.disabled)
                            .on_change(move |v: &SharedString| set(at, 2, v.clone())),
                    ),
                )
                .child(secondary(
                    icon_button()
                        .glyph(Glyph::Minus)
                        .label(SharedString::from(copy::QUERY_REMOVE))
                        .size(Size::Small)
                        .disabled(props.disabled)
                        .on_press(move || {
                            let now = props.value.get_untracked();
                            cx.emit(QueryBuilderEvent::Change(remove_row(&now, 3, at)));
                        }),
                    false,
                )),
        )
    };
    let modes = || {
        vec![
            SharedString::from(copy::QUERY_MATCH_ALL),
            SharedString::from(copy::QUERY_MATCH_ANY),
        ]
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(when(
            move || !props.label.get().is_empty(),
            move || label(props.label),
        ))
        .child(when(
            move || props.value.with(Vec::len) >= 6,
            move || {
                view().flex_row().child(
                    segmented_control()
                        .label(props.label)
                        .options(modes())
                        .value(move || {
                            SharedString::from(match props.mode.get() {
                                QueryMatch::All => copy::QUERY_MATCH_ALL,
                                QueryMatch::Any => copy::QUERY_MATCH_ANY,
                            })
                        })
                        .size(props.size)
                        .disabled(props.disabled)
                        .on_change(move |m: &SharedString| {
                            cx.emit(QueryBuilderEvent::Mode(
                                if m.as_ref() == copy::QUERY_MATCH_ANY {
                                    QueryMatch::Any
                                } else {
                                    QueryMatch::All
                                },
                            ))
                        }),
                )
            },
        ))
        .child(each(
            move || (0..props.value.with(Vec::len) / 3).collect::<Vec<_>>(),
            |at| *at,
            row,
        ))
        .child(
            view().flex_row().child(
                button()
                    .label(SharedString::from(copy::QUERY_ADD))
                    .variant(ButtonVariant::Ghost)
                    .size(props.size)
                    .disabled(props.disabled)
                    .on_press(move || {
                        let now = props.value.get_untracked();
                        cx.emit(QueryBuilderEvent::Change(
                            props.fields.with_untracked(|f| added(&now, f)),
                        ));
                    }),
            ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operators_map_both_ways_and_rows_start_on_equals() {
        assert_eq!(key(&shown("contains")), "contains");
        assert_eq!(key("unknown"), "equals");
        let f: Vec<SharedString> = vec!["Track".into(), "Tempo".into()];
        assert_eq!(
            added(&[], &f),
            vec![SharedString::from("Track"), "equals".into(), "".into()]
        );
    }
}
