//! 1935 Voicemail: generated from compose; renders and answers its checks.

use ely_nsh_social::{voicemail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voicemail().names(vec!["Theo".into()]).times(vec!["Mon".into()]).on_delete(move || said.set("delete".into())))))
}

#[test]
fn voicemail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DELETE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:delete").unwrap(), "missing {}; on screen: {:?}", "text:said:delete", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VO_CALL".into(), "QV0S0".into()), ("VO_DELETE".into(), "QV1S0".into()), ("VO_EMPTY".into(), "QV2S0".into()), ("VO_LABEL".into(), "QV3S0".into()), ("VO_LESS".into(), "QV4S0".into()), ("VO_MORE".into(), "QV5S0".into()), ("VO_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voicemail().names(vec!["Theo".into()]).times(vec!["Mon".into()]).on_delete(move || said.set("delete".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voicemail().names(vec!["Theo".into()]).times(vec!["Mon".into()]).on_delete(move || said.set("delete".into())))))
}

#[test]
fn voicemail_overrides_copy() {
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
