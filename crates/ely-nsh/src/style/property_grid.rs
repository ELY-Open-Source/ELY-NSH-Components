//! PropertyGrid: one object's properties, each term beside its editor; terms sit over editors on a phone.

use nsh_core::{element::is_desktop, prelude::*};

use super::{
    form_field::FieldName,
    number_field::number_field,
    select::select,
    switch::switch,
    text_field::text_field,
    tokens::{SPACE_SMALL, Size},
    typography::label,
};

/// The editor a property takes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PropEnum)]
pub enum PropertyKind {
    /// A line of text.
    #[default]
    Text,
    /// A number with steps.
    Number,
    /// On or off: `value` is `"true"` or `"false"`.
    Toggle,
    /// One of `options`.
    Choice,
}

/// One property of a [`PropertyGrid`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct PropertyItem {
    /// Its name; the term and the editor's spoken name.
    pub name: SharedString,
    /// The editor.
    pub kind: PropertyKind,
    /// Its value as text: a number in decimal, `"true"` or `"false"` for a toggle.
    pub value: SharedString,
    /// The choices of a `choice`.
    pub options: Vec<SharedString>,
}

/// The look of a [`PropertyGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PropertyGridVariant {
    /// Terms in a 160pt column beside their editors.
    #[default]
    Default,
    /// Each term over its editor, on every screen.
    Stacked,
}

/// The props of [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PropertyGridProps {
    /// The name above it, uppercased; also what screen readers call the group.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The properties, in order; the app owns the values and hears `onChange`.
    #[prop(default)]
    pub items: Prop<Vec<PropertyItem>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<PropertyGridVariant>,
    /// Small, default or large editors.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// A property's new value.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct PropertyChange {
    /// The property's `name`.
    pub name: SharedString,
    /// Its new value as text.
    pub value: SharedString,
}

/// The events of a [`PropertyGrid`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PropertyGridEvent {
    /// The user changed a property.
    Change(PropertyChange),
}

/// Width of the term column beside the editors.
const TERM: f32 = 160.0;

/// A number value as the editor takes it; text that is no number shows empty.
pub fn number(value: &str) -> Option<f64> {
    value.trim().parse().ok()
}

/// A number as the value text: whole numbers without a fraction.
pub fn decimal(value: Option<f64>) -> SharedString {
    match value {
        None => SharedString::default(),
        Some(v) if v.fract() == 0.0 && v.abs() < 1e15 => format!("{}", v as i64).into(),
        Some(v) => format!("{v}").into(),
    }
}

/// Each row names its editor through the field context, so the term is shown once and spoken by the editor.
#[component]
pub fn PropertyGrid(props: PropertyGridProps, cx: Scope<PropertyGridEvent>) -> impl IntoElement {
    let beside = is_desktop() && props.variant.get_untracked() == PropertyGridVariant::Default;
    let row = move |item: ReadSignal<PropertyItem>, _: ReadSignal<usize>| {
        let name = item.get_untracked().name;
        provide_context(FieldName(Prop::from(name.clone())));
        let report = move |value: SharedString| {
            cx.emit(PropertyGridEvent::Change(PropertyChange {
                name: item.get_untracked().name,
                value,
            }))
        };
        let editor = match item.get_untracked().kind {
            PropertyKind::Text => text_field()
                .value(move || item.get().value)
                .size(props.size)
                .on_change(move |v: &SharedString| report(v.clone()))
                .into_element(),
            PropertyKind::Number => number_field()
                .value(move || number(&item.get().value))
                .size(props.size)
                .on_change(move |v: &Option<f64>| report(decimal(*v)))
                .into_element(),
            PropertyKind::Toggle => switch()
                .checked(move || item.get().value == "true")
                .size(props.size)
                .on_change(move |on: &bool| report(on.to_string().into()))
                .into_element(),
            PropertyKind::Choice => select()
                .options(move || item.get().options)
                .value(move || item.get().value)
                .size(props.size)
                .on_change(move |v: &SharedString| report(v.clone()))
                .into_element(),
        };
        let term = label(name);
        let pair = view()
            .py(px(6.0))
            .gap(if beside { SPACE_SMALL } else { px(8.0) });
        if beside {
            pair.flex_row()
                .items_center()
                .child(term.w(px(TERM)).flex_shrink(0.0))
                .child(view().flex_1().min_w_0().child(editor))
        } else {
            pair.flex_col().child(term).child(editor)
        }
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .child(label(props.label))
        .child(each(
            move || props.items.get(),
            |i| (i.name.clone(), i.kind),
            row,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_and_write_as_plain_decimals() {
        assert_eq!(number(" -6.5 "), Some(-6.5));
        assert_eq!(number("loud"), None);
        assert_eq!(decimal(Some(12.0)), "12");
        assert_eq!(decimal(Some(-0.25)), "-0.25");
        assert_eq!(decimal(None), "");
    }
}
