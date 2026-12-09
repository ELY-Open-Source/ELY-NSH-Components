//! 0035 ListBox: a press on a row chooses it; group headings take no choice.

use ely_base::list_box;
use ely_base::SelectItem;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            list_box()
                .label("presets")
                .items(vec![SelectItem::new("a", "alpha").group("factory"), SelectItem::new("b", "beta").group("user")])
                .on_change(move |v: &String| value.set(v.clone())),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_press_chooses_a_row_not_a_heading() {
    let (mut app, _) = start::<Probe>();
    assert!(app.press("label:user").is_err(), "a heading takes a press");
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
}
