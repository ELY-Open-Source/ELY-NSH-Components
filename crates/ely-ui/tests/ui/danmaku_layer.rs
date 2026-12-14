//! 1984 DanmakuLayer: generated from compose; renders and answers its checks.

use ely_nsh_media::{danmaku_layer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(danmaku_layer().comments(vec!["wow".into(), "nice".into()]).on_show(move |v: &bool| said.set(format!("show {v}").into())))))
}

#[test]
fn danmaku_layer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Show comments overlay").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show false").unwrap(), "missing {}; on screen: {:?}", "text:said:show false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DK_HINT".into(), "QV0S0".into()), ("DK_LANES".into(), "QV1S0".into()), ("DK_LANES_FORMAT".into(), "QV2S0 {value}".into()), ("DK_OFF".into(), "QV3S0".into()), ("DK_ON".into(), "QV4S0".into()), ("DK_PAUSE".into(), "QV5S0".into()), ("DK_PAUSED".into(), "QV6S0".into()), ("DK_PLAY".into(), "QV7S0".into()), ("DK_SEND_LABEL".into(), "QV8S0".into()), ("DK_SHOW".into(), "QV9S0".into()), ("DK_WORDS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3 {n} {max} | QV10S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(danmaku_layer().comments(vec!["wow".into(), "nice".into()]).on_show(move |v: &bool| said.set(format!("show {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(danmaku_layer().comments(vec!["wow".into(), "nice".into()]).on_show(move |v: &bool| said.set(format!("show {v}").into())))))
}

#[test]
fn danmaku_layer_overrides_copy() {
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
