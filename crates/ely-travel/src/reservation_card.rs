//! 1827 ReservationCard: one booking: its name and state, the confirmation code with a copy key, the dates and guests, and keys to manage or cancel. (compose cd2e5442)

use ely_nsh_base::{BadgeVariant, ButtonGroupVariant, CodeVariant, CopyButtonVariant, DescriptionListVariant, PanelVariant, StackVariant, badge, button_group, code, copy_button, description_list, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReservationCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReservationCardProps {
    /// What is booked.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The confirmation code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Dates, guests and room, as shown.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// 0 confirmed, 1 pending, 2 cancelled.
    #[prop(default)]
    pub status: Prop<u32>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ReservationCardVariant>,
}

/// The looks of [`ReservationCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReservationCardVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ReservationCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReservationCardEvent {
    /// 0 manage, 1 cancel.
    #[args(key)]
    Action(u32),
}

/// one booking: its name and state, the confirmation code with a copy key, the dates and guests, and keys to manage or cancel.
#[component]
pub fn ReservationCard(props: ReservationCardProps, cx: Scope<ReservationCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.title).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::RV_STATES()).into_iter().nth(props.status.get().min(2) as usize).unwrap_or_default()))).variant(Prop::bind(move || [BadgeVariant::Accent, BadgeVariant::Outline, BadgeVariant::Ink][props.status.get().min(2) as usize]))
                        )
                        .child(
                            code().text(props.code).variant(CodeVariant::Ink)
                        )
                        .child(
                            copy_button().value(props.code).label(copy::RV_COPY()).variant(CopyButtonVariant::Quiet)
                        )
                )
                .child(
                    description_list().terms(split(copy::RV_TERMS())).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { ReservationCardVariant::Rows => DescriptionListVariant::Rows, ReservationCardVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button_group().label(copy::RV_ACTIONS()).items(split(copy::RV_KEYS())).variant(ButtonGroupVariant::Outline).on_press(move |i: &u32| cx.emit(ReservationCardEvent::Action(*i)))
                )
        })
    })
}
