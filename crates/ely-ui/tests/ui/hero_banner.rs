//! 0617 HeroBanner: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{hero_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hero_banner().titles(vec!["SPRING".into(), "AUTUMN".into()]).bodies(vec!["NEW".into(), "OLD".into()]).actions(vec!["SHOP SPRING".into(), "SHOP AUTUMN".into()]).on_action(move |i: &u32| said.set(format!("go {i}").into()))))
}

#[test]
fn hero_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOP SPRING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 0").unwrap(), "missing {}; on screen: {:?}", "text:said:go 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HB_NO_PHOTO".into(), "QV0S0".into()), ("HB_PAGE".into(), "QV1S0 {n} {total}".into()), ("HB_PAGES".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hero_banner().titles(vec!["SPRING".into(), "AUTUMN".into()]).bodies(vec!["NEW".into(), "OLD".into()]).actions(vec!["SHOP SPRING".into(), "SHOP AUTUMN".into()]).on_action(move |i: &u32| said.set(format!("go {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hero_banner().titles(vec!["SPRING".into(), "AUTUMN".into()]).bodies(vec!["NEW".into(), "OLD".into()]).actions(vec!["SHOP SPRING".into(), "SHOP AUTUMN".into()]).on_action(move |i: &u32| said.set(format!("go {i}").into()))))
}

#[test]
fn hero_banner_overrides_copy() {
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
