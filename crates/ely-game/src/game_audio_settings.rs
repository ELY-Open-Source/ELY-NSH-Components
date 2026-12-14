//! 2097 GameAudioSettings: the game's volumes: music, effects, voice and interface on faders with the master beside them, the output device, and a key to play a test sound. (compose d6285785)

use ely_nsh_base::{ButtonVariant, DropdownMenuVariant, FaderBankEvent, FaderBankVariant, Size, StackVariant, button, dropdown_menu, fader_bank, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GameAudioSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GameAudioSettingsProps {
    /// Music, effects, voice and interface in dB, then master.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// The output device.
    #[prop(default)]
    pub device: Prop<u32>,
    /// The output devices.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// Strips or flush faders.
    #[prop(default)]
    pub variant: Prop<GameAudioSettingsVariant>,
}

/// The looks of [`GameAudioSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GameAudioSettingsVariant {
    /// Strips.
    #[default]
    Strips,
    /// Flush.
    Flush,
}

/// What a [`GameAudioSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GameAudioSettingsEvent {
    /// A level moved: its channel and dB.
    #[args(channel, level)]
    Change(u32, f32),
    /// The test key was pressed.
    Test,
}

/// the game's volumes: music, effects, voice and interface on faders with the master beside them, the output device, and a key to play a test sound.
#[component]
pub fn GameAudioSettings(props: GameAudioSettingsProps, cx: Scope<GameAudioSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    fader_bank().label(copy::GA_TITLE()).channels(split(copy::GA_CHANNELS())).labels(split(copy::GA_MAIN())).values(props.levels)
                        .variant(Prop::bind(move || match props.variant.get() { GameAudioSettingsVariant::Strips => FaderBankVariant::Strips, GameAudioSettingsVariant::Flush => FaderBankVariant::Flush }))
                        .on_change(move |e: &FaderBankEvent| { let FaderBankEvent::Change(c, v) = e; cx.emit(GameAudioSettingsEvent::Change(*c, *v)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::GA_DEVICE()).trigger(Prop::bind(move || props.devices.with(|d| d.get(props.device.get() as usize).cloned().unwrap_or_default()))).items(props.devices).value(props.device).checked(copy::GA_CHECKED()).variant(DropdownMenuVariant::Field)
                        )
                        .child(
                            button().label(copy::GA_TEST()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(GameAudioSettingsEvent::Test))
                        )
                )
        })
    })
}
