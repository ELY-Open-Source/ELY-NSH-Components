//! 2222 ArRemoteAssist: generated from compose; renders and answers its checks.

use ely_nsh_industry::{ar_remote_assist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ar_remote_assist().expert("Lena Vogt").on_end(move || said.set("end".into())))))
}

#[test]
fn ar_remote_assist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Lena Vogt/").unwrap(), "missing {}; on screen: {:?}", "text:/Lena Vogt/", app.screen().texts());
    app.press("label:End").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:end").unwrap(), "missing {}; on screen: {:?}", "text:said:end", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AA_CALL".into(), "QV0S0".into()), ("AA_CALL_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6 | QV1S7 | QV1S8".into()), ("AA_LIVE".into(), "QV2S0".into()), ("AA_MORE".into(), "QV3S0".into()), ("AA_PAUSE".into(), "QV4S0".into()), ("AA_PAUSED".into(), "QV5S0".into()), ("AA_PLAY".into(), "QV6S0".into()), ("AA_TOOLS".into(), "QV7S0".into()), ("AA_TOOL_NAMES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("AA_WITH".into(), "QV9S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ar_remote_assist().expert("Lena Vogt").on_end(move || said.set("end".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ar_remote_assist().expert("Lena Vogt").on_end(move || said.set("end".into())))))
}

#[test]
fn ar_remote_assist_overrides_copy() {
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
