//! 1863 PostComposer: generated from compose; renders and answers its checks.

use ely_nsh_social::{post_composer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_composer().author("Mara").max(280).audiences(vec!["All".into(), "Friends".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn post_composer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Add emoji").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tool 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tool 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PO_AUDIENCE".into(), "QV0S0".into()), ("PO_CLEAR".into(), "QV1S0".into()), ("PO_GROUP".into(), "QV2S0".into()), ("PO_LABEL".into(), "QV3S0".into()), ("PO_MORE".into(), "QV4S0".into()), ("PO_POST".into(), "QV5S0".into()), ("PO_TITLE".into(), "QV6S0".into()), ("PO_TOOLS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("PO_TOOLS_LABEL".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_composer().author("Mara").max(280).audiences(vec!["All".into(), "Friends".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_composer().author("Mara").max(280).audiences(vec!["All".into(), "Friends".into()]).on_tool(move |i: &u32| said.set(format!("tool {i}").into())))))
}

#[test]
fn post_composer_overrides_copy() {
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
