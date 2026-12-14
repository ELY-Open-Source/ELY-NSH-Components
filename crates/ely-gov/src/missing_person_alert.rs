//! 2500 MissingPersonAlert: a missing person alert: the urgent notice, the person's photo and description, where they were last seen, and keys to call or share. (compose 13cd6e1b)

use ely_nsh_base::{AlertVariant, ButtonGroupVariant, DescriptionListVariant, ImageVariant, StackVariant, alert, button_group, description_list, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MissingPersonAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MissingPersonAlertProps {
    /// The missing person.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub photo: Prop<SharedString>,
    /// Age, height, clothing, last seen.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The notice text.
    #[prop(default)]
    pub notice: Prop<SharedString>,
    /// A framed or plated photo.
    #[prop(default)]
    pub variant: Prop<MissingPersonAlertVariant>,
}

/// The looks of [`MissingPersonAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MissingPersonAlertVariant {
    /// A framed photo.
    #[default]
    Frame,
    /// A plated photo.
    Plate,
}

/// What a [`MissingPersonAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MissingPersonAlertEvent {
    /// Call was pressed.
    Call,
    /// Share was pressed.
    Share,
}

/// a missing person alert: the urgent notice, the person's photo and description, where they were last seen, and keys to call or share.
#[component]
pub fn MissingPersonAlert(props: MissingPersonAlertProps, cx: Scope<MissingPersonAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(copy::MP_TITLE().replace("{name}", &props.name.get())))).body(props.notice).variant(AlertVariant::Danger)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            image().src(props.photo).alt(Prop::bind(move || props.name.get())).fallback(copy::MP_NO_PHOTO()).ratio(0.75)
                                .variant(Prop::bind(move || match props.variant.get() { MissingPersonAlertVariant::Frame => ImageVariant::Frame, MissingPersonAlertVariant::Plate => ImageVariant::Plate }))
                        )
                        .child(
                            description_list().title(props.name).terms(split(copy::MP_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    button_group().label(copy::MP_HELP()).items(split(copy::MP_KEYS())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| if *i == 0 { cx.emit(MissingPersonAlertEvent::Call) } else { cx.emit(MissingPersonAlertEvent::Share) })
                )
        })
    })
}
