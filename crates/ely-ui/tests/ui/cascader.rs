//! 0036 Cascader: each branch opens the next column; a leaf chooses the path and shows it in the box.

use ely_base::cascader;
use ely_base::TreeItem;
use nsh_core::prelude::*;

use crate::start;

fn sites() -> Vec<TreeItem> {
    let mut rack = TreeItem::new("n/a1", "a1");
    rack.children = vec![TreeItem::new("n/a1/u1", "u1"), TreeItem::new("n/a1/u2", "u2")];
    let mut north = TreeItem::new("n", "north");
    north.children = vec![rack];
    vec![north, TreeItem::new("s", "south")]
}

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(cascader().label("unit").items(sites()).placeholder("pick").separator(" / ").back("up").on_change(move |v: &Vec<String>| value.set(v.join(","))))
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn branches_open_columns_and_a_leaf_chooses() {
    let (mut app, _) = start::<Probe>();
    app.press("label:unit").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:north").unwrap();
    assert!(app.settle());
    app.press("label:a1").unwrap();
    assert!(app.settle());
    app.press("label:u2").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:n,n/a1,n/a1/u2"), "{:?}", app.screen().texts());
    assert!(app.shows("north / a1 / u2"));
}
