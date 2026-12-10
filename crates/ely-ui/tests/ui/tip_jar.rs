//! 2035 TipJar: generated from compose; renders and answers its checks.

use ely_media::{TipJarEvent, tip_jar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_jar().amounts(vec!["$2".into(), "$5".into()]).currency("$").on_tip(move |e: &TipJarEvent| if let TipJarEvent::Tip(a, _) = e { said.set(format!("tip {a}").into()) }))))
}

#[test]
fn tip_jar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:$5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/\\$5/ >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tip 5").unwrap(), "missing {}; on screen: {:?}", "text:said:tip 5", app.screen().texts());
}
