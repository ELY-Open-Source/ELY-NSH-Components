//! 1021 DormAssignment: a student's room in residence: the hall, room and move-in date, the roommates and whether they are in, a photo of the room, the move-in steps to tick, and a key to ask for a change. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, DescriptionListVariant, ImageVariant, PresenceAvatarsVariant, Size, StackVariant, button, checkbox_group, description_list, image, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DormAssignment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DormAssignmentProps {
    /// Hall, room, floor and move-in date.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The roommates.
    #[prop(default)]
    pub roommates: Prop<Vec<SharedString>>,
    /// Each roommate's status: 0 in, 1 away, 2 busy, 3 not arrived.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// A photo of the room.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<DormAssignmentVariant>,
}

/// The looks of [`DormAssignment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DormAssignmentVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`DormAssignment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DormAssignmentEvent {
    /// The ticked move-in steps changed.
    #[args(done)]
    Steps(Vec<String>),
    /// A room change was asked for.
    Change,
}

/// a student's room in residence: the hall, room and move-in date, the roommates and whether they are in, a photo of the room, the move-in steps to tick, and a key to ask for a change.
#[component]
pub fn DormAssignment(props: DormAssignmentProps, cx: Scope<DormAssignmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    description_list().title(copy::DM_TITLE()).terms(split(copy::DM_TERMS())).details(props.facts)
                        .variant(Prop::bind(move || match props.variant.get() { DormAssignmentVariant::Rows => DescriptionListVariant::Rows, DormAssignmentVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    presence_avatars().label(copy::DM_ROOMMATES()).names(props.roommates).statuses(props.statuses).labels(split(copy::DM_STATUSES())).max(4).variant(PresenceAvatarsVariant::Roster).size(Size::Small)
                )
                .child(
                    image().src(props.src).alt(copy::DM_PHOTO()).fallback(copy::DM_NO_PHOTO()).ratio(1.5).variant(ImageVariant::Plate)
                )
                .child(
                    checkbox_group().label(copy::DM_STEPS()).items(split(copy::DM_STEP_NAMES())).variant(CheckboxGroupVariant::List).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(DormAssignmentEvent::Steps(v.clone())))
                )
                .child(
                    button().label(copy::DM_CHANGE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(DormAssignmentEvent::Change))
                )
        })
    })
}
