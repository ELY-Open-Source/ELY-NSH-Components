//! Container: a page's measure, centered, with the library's side margins.

use nsh_core::prelude::*;

use super::tokens::{SPACE, Size};

/// The props of [`Container`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ContainerProps {
    /// The widest it gets: 640, 960 or 1280 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The page's content.
    pub children: Prop<Children>,
}

/// The widest a container gets at a size.
pub fn measure(size: Size) -> f32 {
    match size {
        Size::Small => 640.0,
        Size::Default => 960.0,
        Size::Large => 1280.0,
    }
}

/// Full width up to its measure, centered, 24 pt in from each side.
#[component]
pub fn Container(props: ContainerProps) -> impl IntoElement {
    view()
        .flex_col()
        .w_full()
        .mx(nsh_core::geometry::auto())
        .max_w(move || px(measure(props.size.get())))
        .px(SPACE)
        .child(props.children)
}
