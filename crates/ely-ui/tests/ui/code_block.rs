//! 0064 CodeBlock: one numbered row per line; the copy key copies and reports.

use ely_base::code_block;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let copied = signal(false);
    view()
        .child(code_block().code("a = 1\nb = 2\nc = 3").title("bench.toml").copy("copy config").marked(vec![2]).on_copy(move || copied.set(true)))
        .child(text(move || format!("copied:{}", copied.get())))
}

#[test]
fn lines_are_numbered_and_copied() {
    let (mut app, _) = start::<Probe>();
    assert!(app.settle(), "the app never settled");
    for t in ["1", "2", "3", "a = 1", "c = 3", "BENCH.TOML"] {
        assert!(app.shows(t), "{t}: {:?}", app.screen().texts());
    }
    app.press("label:copy config").unwrap();
    assert!(app.settle());
    assert!(app.shows("copied:true"), "{:?}", app.screen().texts());
}
