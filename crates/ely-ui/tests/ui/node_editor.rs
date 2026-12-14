//! 0266 NodeEditor: modules come chained; add and delete report the board; two sockets connect.

use ely_nsh_base::node_editor;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(text(move || format!("said:{}", said.get())))
        .child(
            node_editor()
                .label("patch")
                .nodes(vec!["OSC".into(), "VCA".into(), "OUT".into()])
                .ports(vec!["IN".into(), "OUT".into(), "CV".into(), "GATE".into()])
                .labels(vec!["add".into(), "delete".into(), "drag a cable".into(), "zoom".into()])
                .on_change(move |e: &ely_nsh_base::NodeEditorEvent| said.set(format!("{e:?}")))
                .on_connect(move |e: &ely_nsh_base::NodeEditorEvent| said.set(format!("{e:?}"))),
        )
}

#[test]
fn two_sockets_connect() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    app.press("label:OSC GATE").unwrap();
    app.press("label:OUT CV").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Change(3, 3)"), "{:?}", app.screen().texts());
}

#[test]
fn add_and_delete_report_the_board() {
    let (mut app, _) = start::<Probe>();
    app.press("label:add").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Change(4, 2)"), "{:?}", app.screen().texts());
    app.press("label:delete").unwrap();
    assert!(app.settle());
    assert!(app.shows("said:Change(3, 2)"), "{:?}", app.screen().texts());
}

