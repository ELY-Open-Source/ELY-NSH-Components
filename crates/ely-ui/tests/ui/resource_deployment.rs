//! 2453 ResourceDeployment: generated from compose; renders and answers its checks.

use ely_gov::{ResourceDeploymentEvent, resource_deployment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(resource_deployment().resources(vec!["Pumps".into(), "Boats".into()]).free(vec![10.0, 1.0]).out(vec![2.0, 0.0]).sites(vec!["Dock 4".into()]).on_send(move |e: &ResourceDeploymentEvent| { let ResourceDeploymentEvent::Send(r, n, s) = e; said.set(format!("send {r} {n} {s}").into()) }))))
}

#[test]
fn resource_deployment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("text:/^Dock 4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Dock 4$/i", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("pageup").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DEPLOY UNITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0 10 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0 10 0", app.screen().texts());
    app.press("text:/^Boats$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DEPLOY UNITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 1 1 0").unwrap(), "missing {}; on screen: {:?}", "text:said:send 1 1 0", app.screen().texts());
}
