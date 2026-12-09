//! 0099 HStack: children in a row, the gap set by its size.

use ely_base::{Size, button, h_stack};
use nsh_core::prelude::*;

use crate::{frame, start};

#[component]
fn Probe() -> impl IntoElement {
    view()
        .child(h_stack().size(Size::Small).child(button().label("a")).child(button().label("b")))
        .child(h_stack().size(Size::Large).child(button().label("c")).child(button().label("d")))
}

#[test]
fn size_sets_the_gap() {
    let (app, seen) = start::<Probe>();
    let gap = |left: &str, right: &str| {
        let a = frame(&seen, app.screen().press_target(left).unwrap().unwrap());
        let b = frame(&seen, app.screen().press_target(right).unwrap().unwrap());
        assert_eq!(a.origin.y, b.origin.y, "{left} and {right} are not in a row");
        b.origin.x - (a.origin.x + a.size.width)
    };
    assert_eq!(gap("A", "B"), px(4.0));
    assert_eq!(gap("C", "D"), px(16.0));
}
