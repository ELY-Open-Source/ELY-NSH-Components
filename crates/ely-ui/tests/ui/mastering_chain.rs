//! 1382 MasteringChain: generated from compose; renders and answers its checks.

use ely_audio::{mastering_chain};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mastering_chain().stages(vec!["EQ".into(), "Limiter".into()]).notes(vec!["Tone".into(), "Level".into()]).current(1).readings(vec!["-14 LUFS".into(), "-1 dBTP".into(), "6 LU".into()]).on_compare(move |v: &bool| said.set(format!("ab {v}").into())))))
}

#[test]
fn mastering_chain_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-14 LUFS").unwrap(), "missing {}; on screen: {:?}", "text:-14 LUFS", app.screen().texts());
    app.press("text:BYPASS CHAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ab true").unwrap(), "missing {}; on screen: {:?}", "text:said:ab true", app.screen().texts());
}
