//! 1600 DeviceDetail: one device's facts: its model, firmware, address, protocol and when it was added, with keys to rename, move or remove it. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, DescriptionListVariant, HeadingVariant, Size, StackVariant, button_group, description_list, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceDetailProps {
    /// The device.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The model, firmware, address, protocol and date added, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<DeviceDetailVariant>,
}

/// The looks of [`DeviceDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceDetailVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`DeviceDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceDetailEvent {
    /// A key was pressed: 0 rename, 1 move, 2 remove.
    #[args(action)]
    Act(u32),
}

/// one device's facts: its model, firmware, address, protocol and when it was added, with keys to rename, move or remove it.
#[component]
pub fn DeviceDetail(props: DeviceDetailProps, cx: Scope<DeviceDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).variant(HeadingVariant::Title)
                )
                .child(
                    description_list().title(copy::DD_ABOUT()).terms(split(copy::DD_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { DeviceDetailVariant::Rows => DescriptionListVariant::Rows, DeviceDetailVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button_group().label(copy::DD_ACTIONS()).items(split(copy::DD_KEYS())).variant(ButtonGroupVariant::Outline).size(Size::Small).on_press(move |k: &u32| cx.emit(DeviceDetailEvent::Act(*k)))
                )
        })
    })
}
