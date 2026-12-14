//! 2265 AlarmShelving: generated from compose; renders and answers its checks.

use ely_nsh_industry::{alarm_shelving};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_shelving().tag("LS-12").message("Level switch chatter").until("14:30").on_unshelve(move || said.set("back".into())))))
}

#[test]
fn alarm_shelving_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/14:30/").unwrap(), "missing {}; on screen: {:?}", "text:/14:30/", app.screen().texts());
    app.press("text:UNSHELVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:back").unwrap(), "missing {}; on screen: {:?}", "text:said:back", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AS_FOR".into(), "QV0S0".into()), ("AS_SHELVE".into(), "QV1S0".into()), ("AS_SPANS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AS_UNSHELVE".into(), "QV3S0".into()), ("AS_UNTIL".into(), "QV4S0 {time}".into()), ("AS_WHY".into(), "QV5S0".into()), ("AS_WHY_HINT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_shelving().tag("LS-12").message("Level switch chatter").until("14:30").on_unshelve(move || said.set("back".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_shelving().tag("LS-12").message("Level switch chatter").until("14:30").on_unshelve(move || said.set("back".into())))))
}

#[test]
fn alarm_shelving_overrides_copy() {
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
