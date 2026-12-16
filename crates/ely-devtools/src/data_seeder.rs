//! 1234 DataSeeder: filling a table with test data: the table, how many rows, which columns to fill, a progress bar while it runs, and a key to start. (compose 82517136)

use ely_nsh_base::{CheckboxGroupVariant, FormVariant, NumberRange, ProgressBarVariant, SelectItem, Size, checkbox_group, form, number_field, progress_bar, select};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataSeeder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataSeederProps {
    /// The tables.
    #[prop(default)]
    pub tables: Prop<Vec<SharedString>>,
    /// The chosen table's columns.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// Rows written so far, in percent.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<DataSeederVariant>,
}

/// The looks of [`DataSeeder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataSeederVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`DataSeeder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataSeederEvent {
    /// Seeding was started.
    #[args(table, rows, columns)]
    Seed(u32, u32, Vec<String>),
}

/// filling a table with test data: the table, how many rows, which columns to fill, a progress bar while it runs, and a key to start.
#[component]
pub fn DataSeeder(props: DataSeederProps, cx: Scope<DataSeederEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let table = signal(0u32);
            let count = signal(100.0f64);
            let picked = signal(props.columns.get_untracked());
            effect(move || picked.set(props.columns.get()));
            form().title(copy::DS_TITLE()).submit(copy::DS_START()).reset("").message("").invalid(false).loading(Prop::bind(move || props.progress.get() > 0.0 && props.progress.get() < 100.0))
                .variant(Prop::bind(move || match props.variant.get() { DataSeederVariant::Sheet => FormVariant::Sheet, DataSeederVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(DataSeederEvent::Seed(table.get(), count.get() as u32, picked.get().iter().map(|x| x.to_string()).collect())))
                .child(
                    select().label(copy::DS_TABLE()).placeholder(copy::DS_PICK()).clear("").size(Size::Small)
                        .items(Prop::bind(move || props.tables.with(|t| t.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>())))
                        .value(Prop::bind(move || Some(SharedString::from(table.get().to_string()))))
                        .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { table.set(i) } })
                )
                .child(
                    number_field().label(copy::DS_ROWS()).hint(copy::DS_ROWS_HINT()).value(Prop::bind(move || count.get())).range(NumberRange::new(1.0, 100_000.0, 1.0)).size(Size::Small).on_change(move |v: &f64| count.set(*v))
                )
                .child(
                    checkbox_group().label(copy::DS_COLUMNS()).items(props.columns).value(Prop::bind(move || picked.get())).variant(CheckboxGroupVariant::List).size(Size::Small)
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
                .child(
                    progress_bar().label(copy::DS_PROGRESS()).value(props.progress).format(copy::DS_FORMAT()).variant(ProgressBarVariant::Scan)
                )
        })
    })
}
