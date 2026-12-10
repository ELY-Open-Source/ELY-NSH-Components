//! 2235 LabelPrinting: generated from compose; renders and answers its checks.

use ely_industry::{label_printing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(label_printing().product("Bracket B-12").lot("L-0420").code("0420123456789").on_print(move |v: &f64| said.set(format!("print {v}").into())))))
}

#[test]
fn label_printing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PRINT LABEL >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:PRINT LABEL >> nth=0", app.screen().texts());
    app.press("text:PRINT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print 1").unwrap(), "missing {}; on screen: {:?}", "text:said:print 1", app.screen().texts());
}
