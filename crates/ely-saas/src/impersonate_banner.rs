//! 1098 ImpersonateBanner: a support agent signed in as a customer: a banner naming who is being viewed, the time left before the session ends, and a key to go back. (compose 3f0af7ff)

use ely_nsh_base::{BannerVariant, CountdownVariant, Size, StackVariant, banner, countdown, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ImpersonateBanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ImpersonateBannerProps {
    /// Who is being viewed.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// When the session ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub until: Prop<f64>,
    /// An info or warning banner.
    #[prop(default)]
    pub variant: Prop<ImpersonateBannerVariant>,
}

/// The looks of [`ImpersonateBanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ImpersonateBannerVariant {
    /// A warning banner.
    #[default]
    Warning,
    /// An info banner.
    Info,
}

/// What a [`ImpersonateBanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ImpersonateBannerEvent {
    /// Going back to one's own account was asked for.
    Exit,
}

/// a support agent signed in as a customer: a banner naming who is being viewed, the time left before the session ends, and a key to go back.
#[component]
pub fn ImpersonateBanner(props: ImpersonateBannerProps, cx: Scope<ImpersonateBannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    banner().message(Prop::bind(move || SharedString::from(copy::IB_MESSAGE().replace("{name}", &props.name.get())))).action(copy::IB_EXIT())
                        .variant(Prop::bind(move || match props.variant.get() { ImpersonateBannerVariant::Warning => BannerVariant::Warning, ImpersonateBannerVariant::Info => BannerVariant::Info }))
                        .on_action(move || cx.emit(ImpersonateBannerEvent::Exit))
                )
                .child(
                    countdown().label(copy::IB_LEFT()).target(props.until).units(split(copy::IB_UNITS())).done(copy::IB_OVER()).variant(CountdownVariant::Inline).size(Size::Small)
                )
        })
    })
}
