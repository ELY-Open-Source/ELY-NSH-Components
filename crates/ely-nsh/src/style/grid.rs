//! Grid: children in equal columns one gap apart; phones keep at most two columns.

use nsh_core::{element::is_desktop, prelude::*};

use super::{stack::space, tokens::Size};

/// The props of [`Grid`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct GridProps {
    /// Columns on desktops, 1 to 12.
    #[prop(default = 4)]
    pub columns: Prop<u16>,
    /// The gap: 12, 24 or 36 pt.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The cells, in reading order.
    pub children: Prop<Children>,
}

/// The columns shown: the asked count held to 1–12, and at most two off the desktop.
pub fn columns(asked: u16, desktop: bool) -> u16 {
    let held = asked.clamp(1, 12);
    if desktop { held } else { held.min(2) }
}

/// A CSS-style grid on NSH's layout.
#[component]
pub fn Grid(props: GridProps) -> impl IntoElement {
    let desktop = is_desktop();
    view()
        .grid()
        .w_full()
        .grid_cols(move || columns(props.columns.get(), desktop))
        .gap(move || space(props.size.get()))
        .child(props.children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_keep_two_columns_and_counts_stay_in_range() {
        assert_eq!(columns(4, true), 4);
        assert_eq!(columns(4, false), 2);
        assert_eq!(columns(1, false), 1);
        assert_eq!(columns(0, true), 1);
        assert_eq!(columns(40, true), 12);
    }
}
