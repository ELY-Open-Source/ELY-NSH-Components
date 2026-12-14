//! 1713 FindMyCar: where the car is parked: the level, bay and walk, keys to flash the lights or sound the horn, and a link to walk there. (compose eaaaed5c)

use ely_nsh_base::{DescriptionListVariant, StackVariant, button_group, description_list, link, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FindMyCar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FindMyCarProps {
    /// The level, bay and walk, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<FindMyCarVariant>,
}

/// The looks of [`FindMyCar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FindMyCarVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`FindMyCar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FindMyCarEvent {
    /// 0 flash, 1 horn.
    #[args(signal)]
    Signal(u32),
    /// Walk there was pressed.
    Walk,
}

/// where the car is parked: the level, bay and walk, keys to flash the lights or sound the horn, and a link to walk there.
#[component]
pub fn FindMyCar(props: FindMyCarProps, cx: Scope<FindMyCarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::FM_TITLE()).terms(split(copy::FM_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { FindMyCarVariant::Rows => DescriptionListVariant::Rows, FindMyCarVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button_group().label(copy::FM_SIGNALS()).items(split(copy::FM_KEYS())).on_press(move |i: &u32| cx.emit(FindMyCarEvent::Signal(*i)))
                )
                .child(
                    link().text(copy::FM_WALK()).on_press(move || cx.emit(FindMyCarEvent::Walk))
                )
        })
    })
}
