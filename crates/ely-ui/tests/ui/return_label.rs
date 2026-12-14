//! 0652 ReturnLabel: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{return_label};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_label().code("RT-5521").carrier("POSTNORD").on_print(move || said.set("print".into()))))
}

#[test]
fn return_label_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PRINT LABEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RB_CODE".into(), "QV0S0".into()), ("RB_LATE".into(), "QV1S0".into()), ("RB_LINES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("RB_PRINT".into(), "QV3S0".into()), ("RB_SEND_BY".into(), "QV4S0".into()), ("RB_TITLE".into(), "QV5S0".into()), ("RB_TO".into(), "QV6S0".into()), ("RB_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_label().code("RT-5521").carrier("POSTNORD").on_print(move || said.set("print".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_label().code("RT-5521").carrier("POSTNORD").on_print(move || said.set("print".into()))))
}

#[test]
fn return_label_overrides_copy() {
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
