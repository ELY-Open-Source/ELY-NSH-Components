//! 1440 ArchiveBrowser: projects put away: the month to look in, the projects archived then with date and size, and a key to restore one. (compose dd463052)

use ely_nsh_base::{ButtonVariant, DataTableVariant, MonthPickerVariant, Size, StackVariant, button, data_table, month_picker, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArchiveBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArchiveBrowserProps {
    /// The month shown, as 2026-11.
    #[prop(default)]
    pub month: Prop<SharedString>,
    /// The rows: project, archived on, size.
    #[prop(default)]
    pub projects: Prop<Vec<Vec<SharedString>>>,
    /// Month or year picker.
    #[prop(default)]
    pub variant: Prop<ArchiveBrowserVariant>,
}

/// The looks of [`ArchiveBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArchiveBrowserVariant {
    /// Months.
    #[default]
    Month,
    /// Years.
    Year,
}

/// What a [`ArchiveBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArchiveBrowserEvent {
    /// Another month was picked.
    #[args(month)]
    Month(String),
    /// A project was chosen.
    #[args(project)]
    Select(u32),
    /// Restore was pressed.
    Restore,
}

/// projects put away: the month to look in, the projects archived then with date and size, and a key to restore one.
#[component]
pub fn ArchiveBrowser(props: ArchiveBrowserProps, cx: Scope<ArchiveBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    month_picker().label(copy::AB_MONTH()).value(props.month).months(split(copy::AB_MONTHS())).controls(split(copy::AB_CONTROLS()))
                        .variant(Prop::bind(move || match props.variant.get() { ArchiveBrowserVariant::Month => MonthPickerVariant::Month, ArchiveBrowserVariant::Year => MonthPickerVariant::Year }))
                        .on_change(move |m: &String| cx.emit(ArchiveBrowserEvent::Month(m.clone())))
                )
                .child(
                    data_table().label(copy::AB_TABLE()).columns(split(copy::AB_COLUMNS())).rows(props.projects).empty(copy::AB_EMPTY()).variant(DataTableVariant::Ledger).size(Size::Small).on_select(move |i: &u32| cx.emit(ArchiveBrowserEvent::Select(*i)))
                )
                .child(
                    button().label(copy::AB_RESTORE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ArchiveBrowserEvent::Restore))
                )
        })
    })
}
