//! 2208 MaintenanceWorkOrder: a work order to raise: the asset and number, a title, the priority, what is wrong, and the date it is due. (compose 0b56c0d9)

use ely_nsh_base::{FormVariant, Size, date_picker, form, segmented_control, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MaintenanceWorkOrder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MaintenanceWorkOrderProps {
    /// The asset.
    #[prop(default)]
    pub asset: Prop<SharedString>,
    /// The work order number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<MaintenanceWorkOrderVariant>,
}

/// The looks of [`MaintenanceWorkOrder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MaintenanceWorkOrderVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`MaintenanceWorkOrder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaintenanceWorkOrderEvent {
    /// The work order was raised.
    #[args(title, priority, text)]
    Submit(String, u32, String),
}

/// a work order to raise: the asset and number, a title, the priority, what is wrong, and the date it is due.
#[component]
pub fn MaintenanceWorkOrder(props: MaintenanceWorkOrderProps, cx: Scope<MaintenanceWorkOrderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let title = signal(String::new());
            let priority = signal(1u32);
            let text = signal(String::new());
            form().title(Prop::bind(move || SharedString::from(copy::MW_TITLE().replace("{n}", &props.number.get()).replace("{asset}", &props.asset.get())))).submit(copy::MW_SUBMIT()).reset(copy::MW_RESET())
                .variant(Prop::bind(move || match props.variant.get() { MaintenanceWorkOrderVariant::Sheet => FormVariant::Sheet, MaintenanceWorkOrderVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(MaintenanceWorkOrderEvent::Submit(title.get_untracked(), priority.get_untracked(), text.get_untracked())))
                .on_reset(move || { title.set(String::new()); priority.set(1); text.set(String::new()) })
                .child(
                    text_field().label(copy::MW_SUMMARY()).placeholder(copy::MW_SUMMARY_HINT()).value(Prop::bind(move || SharedString::from(title.get()))).on_change(move |v: &String| title.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::MW_PRIORITY()).items(split(copy::MW_PRIORITIES())).value(Prop::bind(move || priority.get())).on_change(move |i: &u32| priority.set(*i))
                )
                .child(
                    text_area().label(copy::MW_PROBLEM()).placeholder(copy::MW_PROBLEM_HINT()).value(Prop::bind(move || SharedString::from(text.get()))).on_change(move |v: &String| text.set(v.clone()))
                )
                .child(
                    date_picker().label(copy::MW_DUE()).size(Size::Small)
                )
        })
    })
}
