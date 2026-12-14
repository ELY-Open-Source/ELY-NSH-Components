//! 1937 CallMinimized: generated from compose; renders and answers its checks.

use ely_nsh_social::{call_minimized};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_minimized().name("Mara").seconds(61).on_expand(move || said.set("expand".into())))))
}

#[test]
fn call_minimized_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Expand call").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:expand").unwrap(), "missing {}; on screen: {:?}", "text:said:expand", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CX_END".into(), "QV0S0".into()), ("CX_EXPAND".into(), "QV1S0".into()), ("CX_MUTE".into(), "QV2S0".into()), ("CX_RETURN".into(), "QV3S0 {name}".into()), ("CX_UNMUTE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_minimized().name("Mara").seconds(61).on_expand(move || said.set("expand".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_minimized().name("Mara").seconds(61).on_expand(move || said.set("expand".into())))))
}

#[test]
fn call_minimized_overrides_copy() {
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
