//! 0004 ButtonGroup: each segment reports its index; the row is one group.

use ely_base::button_group;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let last = signal(None::<u32>);
    view()
        .child(
            button_group()
                .label("view")
                .items(vec!["day".into(), "week".into(), "month".into()])
                .on_press(move |i: &u32| last.set(Some(*i))),
        )
        .child(text(move || format!("last:{:?}", last.get())))
}

#[test]
fn a_segment_reports_its_index() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().count("role:group[view]"), Ok(1));
    app.press("WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:Some(1)"), "{:?}", app.screen().texts());
    app.press("MONTH").unwrap();
    assert!(app.settle());
    assert!(app.shows("last:Some(2)"));
}
