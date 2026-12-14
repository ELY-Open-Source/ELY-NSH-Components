//! 1428 ProxyStatus: generated from compose; renders and answers its checks.

use ely_nsh_video::{proxy_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(proxy_status().clips(vec!["A001.mov".into()]).progress(vec![0.4]).states(vec![1]).rates(vec![2000000.0]).etas(vec![30.0]).on_use(move |v: &bool| said.set(format!("use {v}").into())))))
}

#[test]
fn proxy_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/A001.mov/i").unwrap(), "missing {}; on screen: {:?}", "text:/A001.mov/i", app.screen().texts());
    app.press("label:/Use proxy media/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use true").unwrap(), "missing {}; on screen: {:?}", "text:said:use true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PX_HINT".into(), "QV0S0".into()), ("PX_OFF".into(), "QV1S0".into()), ("PX_ON".into(), "QV2S0".into()), ("PX_QUEUE".into(), "QV3S0".into()), ("PX_USE".into(), "QV4S0".into()), ("PX_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 {name} | QV5S6 {rate} | QV5S7 {eta} | QV5S8 {n} {total} | QV5S9 | QV5S10 | QV5S11 | QV5S12".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(proxy_status().clips(vec!["A001.mov".into()]).progress(vec![0.4]).states(vec![1]).rates(vec![2000000.0]).etas(vec![30.0]).on_use(move |v: &bool| said.set(format!("use {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(proxy_status().clips(vec!["A001.mov".into()]).progress(vec![0.4]).states(vec![1]).rates(vec![2000000.0]).etas(vec![30.0]).on_use(move |v: &bool| said.set(format!("use {v}").into())))))
}

#[test]
fn proxy_status_overrides_copy() {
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
