//! 0226 SankeyChart: labels its nodes; a chip picks a node and the readout gives its throughput.

use ely_base::{SankeyChartVariant, sankey_chart};
use nsh_core::prelude::*;

use crate::start;

fn names(s: &str) -> Vec<SharedString> {
    s.split(' ').map(|w| SharedString::from(w.to_string())).collect()
}

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view()
        .child(sankey_chart().label("flow").nodes(names("xlr line bus")).links(vec![vec![0.0, 2.0, 6.0], vec![1.0, 2.0, 4.0]]).unit("ch").on_hover(move |i: &Option<u32>| said.set(format!("{i:?}"))))
        .child(sankey_chart().label("ruled").nodes(names("a b")).links(vec![vec![0.0, 1.0, 1.0]]).variant(SankeyChartVariant::Ruled))
        .child(text(move || format!("said:{}", said.get())))
}

#[test]
fn a_chip_reads_a_node() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("XLR") && app.shows("BUS"), "{:?}", app.screen().texts());
    app.press("label:bus").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:Some(2)") && app.shows("10.0 CH"), "{:?}", app.screen().texts());
}
