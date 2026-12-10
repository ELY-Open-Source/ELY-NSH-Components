//! 1428 ProxyStatus: generated from compose; renders and answers its checks.

use ely_video::{proxy_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(proxy_status().clips(vec!["A001.mov".into()]).progress(vec![0.4]).states(vec![1]).rates(vec![2000000.0]).etas(vec![30.0]).on_use(move |v: &bool| said.set(format!("use {v}").into())))))
}

#[test]
fn proxy_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/A001.mov/i").unwrap(), "missing {}; on screen: {:?}", "text:/A001.mov/i", app.screen().texts());
    app.press("label:/Use proxy media/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use true").unwrap(), "missing {}; on screen: {:?}", "text:said:use true", app.screen().texts());
}
