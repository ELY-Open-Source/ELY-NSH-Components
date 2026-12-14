//! 1243 DnsRecordTable: a zone's DNS records: the zone's name, the records as cells to edit in place, and a row to add a record by type, name and value. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, EditableTableEvent, EditableTableVariant, HeadingVariant, Size, StackVariant, button, editable_table, heading, segmented_control, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DnsRecordTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DnsRecordTableProps {
    /// The zone.
    #[prop(default)]
    pub zone: Prop<SharedString>,
    /// Each record's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each record's type.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each record's value.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Each record's TTL in seconds.
    #[prop(default)]
    pub ttls: Prop<Vec<u32>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<DnsRecordTableVariant>,
}

/// The looks of [`DnsRecordTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DnsRecordTableVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`DnsRecordTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DnsRecordTableEvent {
    /// A cell was edited.
    #[args(record, column, value)]
    Edit(u32, u32, String),
    /// A record was added: its type's index, name and value.
    #[args(kind, name, value)]
    Add(u32, String, String),
}

/// a zone's DNS records: the zone's name, the records as cells to edit in place, and a row to add a record by type, name and value.
#[component]
pub fn DnsRecordTable(props: DnsRecordTableProps, cx: Scope<DnsRecordTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let name = signal(String::new());
            let value = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let pick = |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.zone).variant(HeadingVariant::Section)
                )
                .child(
                    editable_table().label(copy::DN_LABEL()).columns(split(copy::DN_COLUMNS())).edit(copy::DN_EDIT()).invalid(copy::DN_INVALID())
                        .rows(Prop::bind(move || props.names.with(|n| props.kinds.with(|k| props.values.with(|v| props.ttls.with(|t| (0..n.len()).map(|i| vec![n[i].clone(), pick(k, i), pick(v, i), SharedString::from(t.get(i).copied().unwrap_or(0).to_string())]).collect::<Vec<_>>()))))))
                        .variant(Prop::bind(move || match props.variant.get() { DnsRecordTableVariant::Grid => EditableTableVariant::Grid, DnsRecordTableVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(DnsRecordTableEvent::Edit(*r, *c, v.clone())) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::DN_KIND()).items(split(copy::DN_KINDS())).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| kind.set(*i))
                        )
                        .child(
                            text_field().label(copy::DN_NAME()).placeholder(copy::DN_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                        )
                        .child(
                            text_field().label(copy::DN_VALUE()).placeholder(copy::DN_VALUE_HINT()).size(Size::Small).on_change(move |v: &String| value.set(v.clone()))
                        )
                        .child(
                            button().label(copy::DN_ADD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(DnsRecordTableEvent::Add(kind.get(), name.get(), value.get())))
                        )
                )
        })
    })
}
