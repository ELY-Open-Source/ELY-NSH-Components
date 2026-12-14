//! 1719 OtaUpdate: a software update for the car: the version, size and install time, what is new, the download, and a key held to install. (compose eaaaed5c)

use ely_nsh_base::{DescriptionListVariant, HoldButtonVariant, PanelVariant, ProgressBarVariant, description_list, hold_button, panel, progress_bar, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OtaUpdate`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OtaUpdateProps {
    /// The version, size and install time.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// What is new.
    #[prop(default)]
    pub notes: Prop<SharedString>,
    /// The download, 0 to 100.
    #[prop(default)]
    pub downloaded: Prop<f64>,
    /// A fill or scan bar.
    #[prop(default)]
    pub variant: Prop<OtaUpdateVariant>,
}

/// The looks of [`OtaUpdate`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OtaUpdateVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A scan bar.
    Scan,
}

/// What a [`OtaUpdate`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OtaUpdateEvent {
    /// Install was held.
    Install,
}

/// a software update for the car: the version, size and install time, what is new, the download, and a key held to install.
#[component]
pub fn OtaUpdate(props: OtaUpdateProps, cx: Scope<OtaUpdateEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::OU_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    description_list().title(copy::OU_RELEASE()).terms(split(copy::OU_TERMS())).details(props.details).variant(DescriptionListVariant::Cells)
                )
                .child(
                    truncate().text(props.notes).lines(3).more(copy::OU_MORE()).less(copy::OU_LESS())
                )
                .child(
                    progress_bar().label(copy::OU_DOWNLOAD()).value(props.downloaded).format(copy::OU_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { OtaUpdateVariant::Fill => ProgressBarVariant::Fill, OtaUpdateVariant::Scan => ProgressBarVariant::Scan }))
                )
                .child(
                    hold_button().label(copy::OU_INSTALL()).variant(HoldButtonVariant::Confirm).disabled(Prop::bind(move || props.downloaded.get() < 100.0)).on_confirm(move || cx.emit(OtaUpdateEvent::Install))
                )
        })
    })
}
