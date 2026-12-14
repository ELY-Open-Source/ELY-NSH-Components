//! 2035 TipJar: generated from compose; renders and answers its checks.

use ely_nsh_media::{TipJarEvent, tip_jar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_jar().amounts(vec!["$2".into(), "$5".into()]).currency("$").on_tip(move |e: &TipJarEvent| { let TipJarEvent::Tip(a, _) = e; said.set(format!("tip {a}").into()) }))))
}

#[test]
fn tip_jar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:$5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/\\$5/ >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tip 5").unwrap(), "missing {}; on screen: {:?}", "text:said:tip 5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TJ_AMOUNTS".into(), "QV0S0".into()), ("TJ_NOTE".into(), "QV1S0".into()), ("TJ_NOTE_HINT".into(), "QV2S0".into()), ("TJ_OTHER".into(), "QV3S0".into()), ("TJ_SEND".into(), "QV4S0 {amount}".into()), ("TJ_TITLE".into(), "QV5S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_jar().amounts(vec!["$2".into(), "$5".into()]).currency("$").on_tip(move |e: &TipJarEvent| { let TipJarEvent::Tip(a, _) = e; said.set(format!("tip {a}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tip_jar().amounts(vec!["$2".into(), "$5".into()]).currency("$").on_tip(move |e: &TipJarEvent| { let TipJarEvent::Tip(a, _) = e; said.set(format!("tip {a}").into()) }))))
}

#[test]
fn tip_jar_overrides_copy() {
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
