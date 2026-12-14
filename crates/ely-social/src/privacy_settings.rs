//! 1938 PrivacySettings: privacy by category: a rail of account, messages and profile beside switch and audience rows, with a reset. (compose 514165b9)

use ely_nsh_base::{PreferencesWindowEvent, PreferencesWindowVariant, preferences_window};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PrivacySettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PrivacySettingsProps {
    /// Each row's value: a switch's 1 for on, or the chosen audience.
    #[prop(default)]
    pub values: Prop<Vec<u32>>,
    /// A window or plain.
    #[prop(default)]
    pub variant: Prop<PrivacySettingsVariant>,
}

/// The looks of [`PrivacySettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PrivacySettingsVariant {
    /// A window.
    #[default]
    Window,
    /// Plain.
    Plain,
}

/// What a [`PrivacySettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PrivacySettingsEvent {
    /// A row changed; every row's value follows.
    #[args(values)]
    Change(Vec<u32>),
    /// The settings were reset.
    Reset,
}

/// privacy by category: a rail of account, messages and profile beside switch and audience rows, with a reset.
#[component]
pub fn PrivacySettings(props: PrivacySettingsProps, cx: Scope<PrivacySettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let values = signal(props.values.get_untracked());
            effect(move || values.set(props.values.get()));
            preferences_window().labels(split(copy::PY_WORDS())).categories(split(copy::PY_CATEGORIES())).members(vec![0, 1, 1, 2, 2]).rows(split(copy::PY_ROWS())).hints(split(copy::PY_HINTS()))
                .choices(vec![Vec::new(), split(copy::PY_AUDIENCES()), split(copy::PY_AUDIENCES()), split(copy::PY_AUDIENCES()), Vec::new()]).values(values)
                .variant(Prop::bind(move || match props.variant.get() { PrivacySettingsVariant::Window => PreferencesWindowVariant::Window, PrivacySettingsVariant::Plain => PreferencesWindowVariant::Plain }))
                .on_change(move |e: &PreferencesWindowEvent| { if let PreferencesWindowEvent::Change(row, v) = e { values.update(|all| { if all.len() < 5 { all.resize(5, 0) } all[*row as usize] = *v }); cx.emit(PrivacySettingsEvent::Change(values.get_untracked())) } })
                .on_reset(move || cx.emit(PrivacySettingsEvent::Reset))
        })
    })
}
