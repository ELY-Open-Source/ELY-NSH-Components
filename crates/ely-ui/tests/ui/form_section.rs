//! 0124 FormSection: the header folds and opens the section and reports it; screen readers hear the state.

use ely_base::form_section;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let open = signal(String::from("none"));
    view()
        .child(form_section().title("preamp").index("01").expand("open {name}").collapse("close {name}").child(text("gain")).on_toggle(move |o: &bool| open.set(o.to_string())))
        .child(text(move || format!("open:{}", open.get())))
}

#[test]
fn the_header_toggles() {
    let (mut app, _) = start::<Probe>();
    assert_eq!(app.screen().accessibility_state("label:open preamp").unwrap().expanded, Some(false));
    app.press("label:open preamp").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("open:true"), "{:?}", app.screen().texts());
    assert_eq!(app.screen().accessibility_state("label:close preamp").unwrap().expanded, Some(true));
    app.press("label:close preamp").unwrap();
    assert!(app.settle());
    assert!(app.shows("open:false"));
}
