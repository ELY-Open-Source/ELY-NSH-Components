//! 0027 Select: the box opens the list, a row chooses its value, the clear key empties it.

use ely_base::select;
use ely_base::SelectItem;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            select()
                .label("output")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")])
                .placeholder("pick")
                .clear("clear output")
                .on_change(move |v: &String| value.set(v.clone())),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn a_row_chooses_and_the_clear_key_empties() {
    let (mut app, _) = start::<Probe>();
    app.press("label:output").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    assert!(app.shows("beta"));
    app.press("label:clear output").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"), "{:?}", app.screen().texts());
    assert!(app.shows("pick"));
}
