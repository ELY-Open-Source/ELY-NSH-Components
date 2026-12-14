//! 2181 BuildTargetPicker: building the game: the platforms to build for with what each needs, debug or release, and a build key that names how many targets it will make. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, Size, StackVariant, button, checkbox_group, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BuildTargetPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BuildTargetPickerProps {
    /// The platforms ticked.
    #[prop(default)]
    pub targets: Prop<Vec<SharedString>>,
    /// 0 debug, 1 release.
    #[prop(default)]
    pub config: Prop<u32>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<BuildTargetPickerVariant>,
}

/// The looks of [`BuildTargetPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BuildTargetPickerVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`BuildTargetPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BuildTargetPickerEvent {
    /// A build was started: the platforms and the configuration.
    #[args(platforms, configuration)]
    Build(Vec<String>, u32),
}

/// building the game: the platforms to build for with what each needs, debug or release, and a build key that names how many targets it will make.
#[component]
pub fn BuildTargetPicker(props: BuildTargetPickerProps, cx: Scope<BuildTargetPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(props.targets.get_untracked().into_iter().map(|s| s.to_string()).collect::<Vec<_>>());
            effect(move || picked.set(props.targets.get().into_iter().map(|s| s.to_string()).collect::<Vec<_>>()));
            let config = signal(props.config.get_untracked());
            effect(move || config.set(props.config.get()));
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::BT_TARGETS()).items(split(copy::BT_PLATFORMS())).hints(split(copy::BT_NEEDS())).value(props.targets)
                        .variant(Prop::bind(move || match props.variant.get() { BuildTargetPickerVariant::List => CheckboxGroupVariant::List, BuildTargetPickerVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    segmented_control().label(copy::BT_CONFIG()).items(split(copy::BT_CONFIGS())).value(Prop::bind(move || config.get())).size(Size::Small).on_change(move |i: &u32| config.set(*i))
                )
                .child(
                    button().variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.is_empty())))
                        .label(Prop::bind(move || SharedString::from(copy::BT_BUILD().replace("{n}", &picked.with(|p| p.len()).to_string()))))
                        .on_press(move || cx.emit(BuildTargetPickerEvent::Build(picked.get_untracked(), config.get_untracked())))
                )
        })
    })
}
