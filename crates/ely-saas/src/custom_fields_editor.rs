//! 1133 CustomFieldsEditor: the extra fields a record carries: the fields in an editable table of name, type and help text, and a row to add one by name and type. (compose 3f0af7ff)

use ely_nsh_base::{EditableTableEvent, EditableTableVariant, IconButtonVariant, IconGlyph, Size, StackVariant, dropdown_menu, editable_table, icon_button, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomFieldsEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomFieldsEditorProps {
    /// The fields.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each field's type, an index in `types`.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Each field's help text.
    #[prop(default)]
    pub helps: Prop<Vec<SharedString>>,
    /// The types a field can be.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// A grid or sheet.
    #[prop(default)]
    pub variant: Prop<CustomFieldsEditorVariant>,
}

/// The looks of [`CustomFieldsEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomFieldsEditorVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`CustomFieldsEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomFieldsEditorEvent {
    /// A field was added.
    #[args(name, kind)]
    Add(String, u32),
    /// A cell was edited.
    #[args(field, column, text)]
    Change(u32, u32, String),
}

/// the extra fields a record carries: the fields in an editable table of name, type and help text, and a row to add one by name and type.
#[component]
pub fn CustomFieldsEditor(props: CustomFieldsEditorProps, cx: Scope<CustomFieldsEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let kind = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.names.with(|n| n.iter().enumerate().map(|(i, x)| vec![x.clone(), props.types.with(|t| t.get(props.kinds.with(|k| k.get(i).copied().unwrap_or(0)) as usize).cloned().unwrap_or_default()), props.helps.with(|h| h.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    editable_table().label(copy::CF_LABEL()).columns(split(copy::CF_COLUMNS())).rows(Prop::bind(rows)).edit(copy::CF_EDIT()).invalid(copy::CF_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { CustomFieldsEditorVariant::Grid => EditableTableVariant::Grid, CustomFieldsEditorVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, t) = e; cx.emit(CustomFieldsEditorEvent::Change(*r, *c, t.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::CF_NAME()).placeholder(copy::CF_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                        )
                        .child(
                            dropdown_menu().label(copy::CF_TYPE()).trigger(copy::CF_TYPE()).items(props.types).value(Prop::bind(move || kind.get())).checked(copy::CF_CHECKED()).size(Size::Small).on_change(move |i: &u32| kind.set(*i))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Plus).label(copy::CF_ADD()).variant(IconButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || name.get().trim().is_empty())).on_press(move || cx.emit(CustomFieldsEditorEvent::Add(name.get(), kind.get())))
                        )
                )
        })
    })
}
