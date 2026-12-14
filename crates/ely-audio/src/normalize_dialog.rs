//! 1342 NormalizeDialog: a dialog to bring a clip to a set level: peak or loudness, the target level, the gain it will apply, and apply and cancel keys. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, NumberRange, RadioGroupVariant, Size, SliderVariant, StackVariant, TextVariant, button, dialog, radio_group, slider, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NormalizeDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NormalizeDialogProps {
    /// Shown.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The clip's peak now in dBFS.
    #[prop(default)]
    pub peak: Prop<f32>,
    /// The target level in dBFS.
    #[prop(default)]
    pub target: Prop<f64>,
    /// List or card options.
    #[prop(default)]
    pub variant: Prop<NormalizeDialogVariant>,
}

/// The looks of [`NormalizeDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NormalizeDialogVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`NormalizeDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NormalizeDialogEvent {
    /// Apply was pressed: 0 peak, 1 loudness.
    #[args(mode, target)]
    Apply(u32, f64),
    /// The dialog was closed.
    Cancel,
}

/// a dialog to bring a clip to a set level: peak or loudness, the target level, the gain it will apply, and apply and cancel keys.
#[component]
pub fn NormalizeDialog(props: NormalizeDialogProps, cx: Scope<NormalizeDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let mode = signal(0u32);
            let level = signal(props.target.get_untracked());
            effect(move || level.set(props.target.get()));
            let gain = move || SharedString::from(copy::ND_GAIN().replace("{n}", &format!("{:+.1}", level.get() - props.peak.get() as f64)));
            dialog().open(props.open).title(copy::ND_TITLE()).size(Size::Small).on_close(move || cx.emit(NormalizeDialogEvent::Cancel))
                .child(
                    radio_group().label(copy::ND_MODE()).items(split(copy::ND_MODES())).hints(split(copy::ND_MODE_HINTS())).value(Prop::bind(move || mode.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { NormalizeDialogVariant::List => RadioGroupVariant::List, NormalizeDialogVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| mode.set(*i))
                )
                .child(
                    slider().label(copy::ND_TARGET()).format(copy::ND_TARGET_VALUE()).value(Prop::bind(move || vec![level.get()])).range(NumberRange::new(-30.0, 0.0, 0.1)).variant(SliderVariant::Bar).size(Size::Small).on_change(move |v: &Vec<f64>| level.set(v.first().copied().unwrap_or(-1.0)))
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(gain))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::ND_CANCEL()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(NormalizeDialogEvent::Cancel))
                        )
                        .child(
                            button().label(copy::ND_APPLY()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(NormalizeDialogEvent::Apply(mode.get(), level.get())))
                        )
                )
        })
    })
}
