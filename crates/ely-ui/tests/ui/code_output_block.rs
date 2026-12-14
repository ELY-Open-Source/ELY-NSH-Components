//! 2539 CodeOutputBlock: generated from compose; renders and answers its checks.

use ely_nsh_ai::{code_output_block};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(code_output_block().code("print(42)").file("main.py").output(vec!["INFO: 42".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn code_output_block_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
    assert!(app.screen().matches("text:/main\\.py/i").unwrap(), "missing {}; on screen: {:?}", "text:/main\\.py/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_BUSY".into(), "QV0S0".into()), ("CB_COPY".into(), "QV1S0".into()), ("CB_FILTER".into(), "QV2S0".into()), ("CB_FOLLOW".into(), "QV3S0".into()), ("CB_IDLE".into(), "QV4S0".into()), ("CB_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CB_OUTPUT".into(), "QV6S0".into()), ("CB_PAUSED".into(), "QV7S0".into()), ("CB_RUN".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(code_output_block().code("print(42)").file("main.py").output(vec!["INFO: 42".into()]).on_run(move || said.set("run".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(code_output_block().code("print(42)").file("main.py").output(vec!["INFO: 42".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn code_output_block_overrides_copy() {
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
