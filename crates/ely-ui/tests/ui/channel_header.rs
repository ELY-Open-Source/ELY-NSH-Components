//! 1904 ChannelHeader: generated from compose; renders and answers its checks.

use ely_nsh_social::{channel_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_header().name("general").topic("Say hi").members(40).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn channel_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Search").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 3").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_GROUPS".into(), "QV0S0 | QV0S1".into()), ("CR_LESS".into(), "QV1S0".into()), ("CR_MEMBERS".into(), "QV2S0 {n}".into()), ("CR_MORE".into(), "QV3S0".into()), ("CR_MORE_TOOLS".into(), "QV4S0".into()), ("CR_TOOLS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CR_TOOLS_LABEL".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_header().name("general").topic("Say hi").members(40).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(channel_header().name("general").topic("Say hi").members(40).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn channel_header_overrides_copy() {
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
