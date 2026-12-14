//! 1265 CallStackPanel: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{call_stack_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(call_stack_panel().threads(vec!["main".into()]).functions(vec!["parse".into(), "main".into()]).files(vec!["p.rs".into(), "m.rs".into()]).lines(vec![7, 3]).modules(vec!["app::p".into(), "app".into()]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[test]
fn call_stack_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:app::p").unwrap(), "missing {}; on screen: {:?}", "text:app::p", app.screen().texts());
    app.press("text:MAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:frame 1").unwrap(), "missing {}; on screen: {:?}", "text:said:frame 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_FRAME".into(), "QV0S0".into()), ("CK_LABEL".into(), "QV1S0".into()), ("CK_NONE".into(), "QV2S0".into()), ("CK_PICK".into(), "QV3S0".into()), ("CK_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("CK_THREAD".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(call_stack_panel().threads(vec!["main".into()]).functions(vec!["parse".into(), "main".into()]).files(vec!["p.rs".into(), "m.rs".into()]).lines(vec![7, 3]).modules(vec!["app::p".into(), "app".into()]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(call_stack_panel().threads(vec!["main".into()]).functions(vec!["parse".into(), "main".into()]).files(vec!["p.rs".into(), "m.rs".into()]).lines(vec![7, 3]).modules(vec!["app::p".into(), "app".into()]).on_frame(move |i: &u32| said.set(format!("frame {i}").into())))))
}

#[test]
fn call_stack_panel_overrides_copy() {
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
