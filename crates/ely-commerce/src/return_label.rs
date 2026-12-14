//! 0652 ReturnLabel: the label to send a return back: a code to show at the drop-off, the return address, a print key and how long is left to send it. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CountdownVariant, DescriptionListVariant, PanelVariant, QrCodeVariant, Size, StackVariant, button, countdown, description_list, panel, qr_code, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReturnLabel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReturnLabelProps {
    /// The return code.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The carrier taking it back.
    #[prop(default)]
    pub carrier: Prop<SharedString>,
    /// Where it goes back to.
    #[prop(default)]
    pub address: Prop<Vec<SharedString>>,
    /// The last moment to send it, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub deadline: Prop<f64>,
    /// An ink or accent code.
    #[prop(default)]
    pub variant: Prop<ReturnLabelVariant>,
}

/// The looks of [`ReturnLabel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReturnLabelVariant {
    /// An ink code.
    #[default]
    Ink,
    /// An accent code.
    Accent,
}

/// What a [`ReturnLabel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReturnLabelEvent {
    /// Printing the label was asked for.
    Print,
}

/// the label to send a return back: a code to show at the drop-off, the return address, a print key and how long is left to send it.
#[component]
pub fn ReturnLabel(props: ReturnLabelProps, cx: Scope<ReturnLabelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::RB_TITLE()).meta(props.carrier).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            qr_code().value(props.code).label(copy::RB_CODE()).caption(props.code)
                                .variant(Prop::bind(move || match props.variant.get() { ReturnLabelVariant::Ink => QrCodeVariant::Ink, ReturnLabelVariant::Accent => QrCodeVariant::Accent }))
                        )
                        .child(
                            description_list().title(copy::RB_TO()).terms(split(copy::RB_LINES())).details(props.address).variant(DescriptionListVariant::Rows)
                        )
                )
                .child(
                    countdown().label(copy::RB_SEND_BY()).target(props.deadline).units(split(copy::RB_UNITS())).done(copy::RB_LATE()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    button().label(copy::RB_PRINT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ReturnLabelEvent::Print))
                )
        })
    })
}
