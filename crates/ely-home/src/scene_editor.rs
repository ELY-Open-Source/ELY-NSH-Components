//! 1527 SceneEditor: a scene being built: its name, the devices it sets with what each does, and keys to add a device or save. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, ListVariant, Size, StackVariant, button_group, list, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SceneEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SceneEditorProps {
    /// The scene's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The devices in the scene.
    #[prop(default)]
    pub devices: Prop<Vec<SharedString>>,
    /// What the scene sets each device to.
    #[prop(default)]
    pub settings: Prop<Vec<SharedString>>,
    /// Rows or indexed list.
    #[prop(default)]
    pub variant: Prop<SceneEditorVariant>,
}

/// The looks of [`SceneEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SceneEditorVariant {
    /// Rows.
    #[default]
    Rows,
    /// An indexed list.
    Index,
}

/// What a [`SceneEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SceneEditorEvent {
    /// The name changed.
    #[args(text)]
    Name(String),
    /// A device was picked to edit.
    #[args(index)]
    Pick(u32),
    /// A key was pressed: 0 add a device, 1 save.
    #[args(action)]
    Act(u32),
}

/// a scene being built: its name, the devices it sets with what each does, and keys to add a device or save.
#[component]
pub fn SceneEditor(props: SceneEditorProps, cx: Scope<SceneEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::SE_NAME()).value(props.name).placeholder(copy::SE_PLACEHOLDER()).size(Size::Small).on_change(move |t: &String| cx.emit(SceneEditorEvent::Name(t.clone())))
                )
                .child(
                    list().label(copy::SE_DEVICES()).items(props.devices).descriptions(props.settings).empty(copy::SE_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { SceneEditorVariant::Rows => ListVariant::Rows, SceneEditorVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(SceneEditorEvent::Pick(*i)))
                )
                .child(
                    button_group().label(copy::SE_ACTIONS()).items(split(copy::SE_KEYS())).variant(ButtonGroupVariant::Primary).size(Size::Small).on_press(move |k: &u32| cx.emit(SceneEditorEvent::Act(*k)))
                )
        })
    })
}
