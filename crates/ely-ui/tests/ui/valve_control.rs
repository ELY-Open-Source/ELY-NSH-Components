//! 2188 ValveControl: generated from compose; renders and answers its checks.

use ely_nsh_industry::{valve_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(valve_control().tag("XV-301").position(0.0).on_command(move |v: &bool| said.set(format!("open {v}").into()))).child(valve_control().tag("XV-302").position(40.0).locked(true)))))
}

#[test]
fn valve_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^XV\\-301$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^XV\\-301$/i", app.screen().texts());
    app.press("label:/Valve command/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open true").unwrap(), "missing {}; on screen: {:?}", "text:said:open true", app.screen().texts());
    assert!(app.screen().matches("text:INTERLOCKED").unwrap(), "missing {}; on screen: {:?}", "text:INTERLOCKED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VC_CLOSE".into(), "QV0S0".into()), ("VC_CLOSED".into(), "QV1S0".into()), ("VC_COMMAND".into(), "QV2S0".into()), ("VC_LIMIT".into(), "QV3S0".into()), ("VC_LOCKED".into(), "QV4S0".into()), ("VC_OPEN".into(), "QV5S0".into()), ("VC_OPENED".into(), "QV6S0".into()), ("VC_PERCENT".into(), "QV7S0 {value}".into()), ("VC_POSITION".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(valve_control().tag("XV-301").position(0.0).on_command(move |v: &bool| said.set(format!("open {v}").into()))).child(valve_control().tag("XV-302").position(40.0).locked(true)))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(view().child(valve_control().tag("XV-301").position(0.0).on_command(move |v: &bool| said.set(format!("open {v}").into()))).child(valve_control().tag("XV-302").position(40.0).locked(true)))))
}

#[test]
fn valve_control_overrides_copy() {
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
