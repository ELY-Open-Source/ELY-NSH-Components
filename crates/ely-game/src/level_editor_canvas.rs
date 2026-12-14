//! 2166 LevelEditorCanvas: laying out a level: the board to draw on with select, brush, line, box, ellipse, label and eraser, the layers to draw on, and the grid's snap. (compose d6285785)

use ely_nsh_base::{DropdownMenuVariant, Size, StackVariant, WhiteboardCanvasVariant, dropdown_menu, segmented_control, stack, whiteboard_canvas};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LevelEditorCanvas`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LevelEditorCanvasProps {
    /// The layers.
    #[prop(default)]
    pub layers: Prop<Vec<SharedString>>,
    /// The layer drawn on.
    #[prop(default)]
    pub layer: Prop<u32>,
    /// The snap step: 0 off.
    #[prop(default)]
    pub snap: Prop<u32>,
    /// Dots or ruled board.
    #[prop(default)]
    pub variant: Prop<LevelEditorCanvasVariant>,
}

/// The looks of [`LevelEditorCanvas`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LevelEditorCanvasVariant {
    /// A dotted board.
    #[default]
    Dots,
    /// A ruled board.
    Ruled,
}

/// What a [`LevelEditorCanvas`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LevelEditorCanvasEvent {
    /// The layer changed.
    #[args(layer)]
    Layer(u32),
    /// The snap changed.
    #[args(snap)]
    Snap(u32),
    /// The tool changed.
    #[args(tool)]
    Tool(u32),
}

/// laying out a level: the board to draw on with select, brush, line, box, ellipse, label and eraser, the layers to draw on, and the grid's snap.
#[component]
pub fn LevelEditorCanvas(props: LevelEditorCanvasProps, cx: Scope<LevelEditorCanvasEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::LE_LAYER()).trigger(Prop::bind(move || props.layers.with(|l| l.get(props.layer.get() as usize).cloned().unwrap_or_default()))).items(props.layers).value(props.layer).checked(copy::LE_CHECKED()).variant(DropdownMenuVariant::Field)
                                .on_change(move |i: &u32| cx.emit(LevelEditorCanvasEvent::Layer(*i)))
                        )
                        .child(
                            segmented_control().label(copy::LE_SNAP()).items(split(copy::LE_SNAPS())).value(props.snap).size(Size::Small).on_change(move |i: &u32| cx.emit(LevelEditorCanvasEvent::Snap(*i)))
                        )
                )
                .child(
                    whiteboard_canvas().label(copy::LE_BOARD()).tools(split(copy::LE_TOOLS())).names(split(copy::LE_TOOL_NAMES())).labels(split(copy::LE_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { LevelEditorCanvasVariant::Dots => WhiteboardCanvasVariant::Dots, LevelEditorCanvasVariant::Ruled => WhiteboardCanvasVariant::Ruled }))
                        .on_change(move |i: &u32| cx.emit(LevelEditorCanvasEvent::Tool(*i)))
                )
        })
    })
}
