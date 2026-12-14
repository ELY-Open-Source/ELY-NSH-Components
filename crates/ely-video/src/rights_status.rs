//! 1443 RightsStatus: whether a clip may be used: the clearance tag, the license, territory and expiry, and a warning with a key to ask for more. (compose dd463052)

use ely_nsh_base::{AlertVariant, BadgeVariant, DescriptionListVariant, Size, StackVariant, alert, badge, description_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RightsStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RightsStatusProps {
    /// The clearance: 0 cleared, 1 pending, 2 expiring, 3 expired.
    #[prop(default)]
    pub status: Prop<u32>,
    /// The license, territory and expiry, as shown.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<RightsStatusVariant>,
}

/// The looks of [`RightsStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RightsStatusVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`RightsStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RightsStatusEvent {
    /// Ask for an extension was pressed.
    Request,
}

/// whether a clip may be used: the clearance tag, the license, territory and expiry, and a warning with a key to ask for more.
#[component]
pub fn RightsStatus(props: RightsStatusProps, cx: Scope<RightsStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tag = move || SharedString::from(ely_nsh_base::copy::parts(copy::RS_STATES()).into_iter().nth(props.status.get() as usize).unwrap_or_default());
            let warn = dynamic(move || (props.status.get() >= 2).then(|| alert().title(copy::RS_WARN_TITLE()).body(copy::RS_WARN_BODY()).action(copy::RS_REQUEST()).dismiss(copy::RS_DISMISS()).variant(AlertVariant::Warning).on_action(move || cx.emit(RightsStatusEvent::Request))));
            stack().variant(StackVariant::Column)
                .child(
                    badge().label(Prop::bind(tag)).announce(copy::RS_ANNOUNCE()).variant(Prop::bind(move || if props.status.get() == 0 { BadgeVariant::Ink } else { BadgeVariant::Accent })).size(Size::Small)
                )
                .child(
                    description_list().title(copy::RS_TITLE()).terms(Prop::bind(move || ely_nsh_base::copy::parts(copy::RS_TERMS()).into_iter().map(SharedString::from).collect::<Vec<_>>())).details(props.terms)
                        .variant(Prop::bind(move || match props.variant.get() { RightsStatusVariant::Rows => DescriptionListVariant::Rows, RightsStatusVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    warn
                )
        })
    })
}
