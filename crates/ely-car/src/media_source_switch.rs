//! 1653 MediaSourceSwitch: where the sound comes from: radio, phone, USB or streaming, each a coded tile, the one playing marked. (compose eaaaed5c)

use ely_nsh_base::{AppSwitcherVariant, app_switcher};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MediaSourceSwitch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MediaSourceSwitchProps {
    /// The source playing.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A grid or strip of tiles.
    #[prop(default)]
    pub variant: Prop<MediaSourceSwitchVariant>,
}

/// The looks of [`MediaSourceSwitch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MediaSourceSwitchVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`MediaSourceSwitch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MediaSourceSwitchEvent {
    /// Another source was chosen.
    #[args(source)]
    Switch(u32),
}

/// where the sound comes from: radio, phone, USB or streaming, each a coded tile, the one playing marked.
#[component]
pub fn MediaSourceSwitch(props: MediaSourceSwitchProps, cx: Scope<MediaSourceSwitchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            app_switcher().label(copy::MS_LABEL()).apps(split(copy::MS_SOURCES())).descriptions(split(copy::MS_HINTS())).current(props.current).open(copy::MS_OPEN())
                .variant(Prop::bind(move || match props.variant.get() { MediaSourceSwitchVariant::Grid => AppSwitcherVariant::Grid, MediaSourceSwitchVariant::Strip => AppSwitcherVariant::Strip }))
                .on_switch(move |i: &u32| cx.emit(MediaSourceSwitchEvent::Switch(*i)))
        })
    })
}
