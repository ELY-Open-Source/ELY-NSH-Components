//! 1205 StackTraceView: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{stack_trace_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(stack_trace_view().frames(vec!["render".into(), "lib_call".into()]).files(vec!["app.rs:10".into(), "lib.rs:5".into()]).app(vec![0]).sources(vec!["fn render()".into(), "fn lib_call()".into()]).lines(vec![1, 1]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[test]
fn stack_trace_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:LIB_CALL").unwrap(), "still shows {}; on screen: {:?}", "text:LIB_CALL", app.screen().texts());
    app.press("text:ALL FRAMES").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LIB_CALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frame 1").unwrap(), "missing {}; on screen: {:?}", "text:said:frame 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_COPY".into(), "QV0S0".into()), ("ST_FRAMES".into(), "QV1S0".into()), ("ST_NONE".into(), "QV2S0".into()), ("ST_SCOPES".into(), "QV3S0 | QV3S1".into()), ("ST_SHOW".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(stack_trace_view().frames(vec!["render".into(), "lib_call".into()]).files(vec!["app.rs:10".into(), "lib.rs:5".into()]).app(vec![0]).sources(vec!["fn render()".into(), "fn lib_call()".into()]).lines(vec![1, 1]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(stack_trace_view().frames(vec!["render".into(), "lib_call".into()]).files(vec!["app.rs:10".into(), "lib.rs:5".into()]).app(vec![0]).sources(vec!["fn render()".into(), "fn lib_call()".into()]).lines(vec![1, 1]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[test]
fn stack_trace_view_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
