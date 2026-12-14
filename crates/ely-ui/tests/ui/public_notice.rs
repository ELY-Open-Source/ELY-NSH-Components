//! 2521 PublicNotice: generated from compose; renders and answers its checks.

use ely_nsh_gov::{public_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_notice().titles(vec!["Rezoning of Lot 14".into(), "New bus depot".into()]).bodies(vec!["From farmland to parkland.".into(), "Depot on Quay St.".into()]).dates(vec!["Dec 1".into(), "Dec 5".into()]).deadlines(vec![0.0, 0.0]))))
}

#[test]
fn public_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^From farmland to parkland.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^From farmland to parkland.$/i", app.screen().texts());
    app.press("text:/^New bus depot$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Depot on Quay St.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Depot on Quay St.$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PN_CLOSED".into(), "QV0S0".into()), ("PN_LEFT".into(), "QV1S0".into()), ("PN_NONE".into(), "QV2S0".into()), ("PN_NOTICES".into(), "QV3S0".into()), ("PN_OBJECT".into(), "QV4S0".into()), ("PN_OBJECT_HINT".into(), "QV5S0".into()), ("PN_SEND".into(), "QV6S0".into()), ("PN_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_notice().titles(vec!["Rezoning of Lot 14".into(), "New bus depot".into()]).bodies(vec!["From farmland to parkland.".into(), "Depot on Quay St.".into()]).dates(vec!["Dec 1".into(), "Dec 5".into()]).deadlines(vec![0.0, 0.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_notice().titles(vec!["Rezoning of Lot 14".into(), "New bus depot".into()]).bodies(vec!["From farmland to parkland.".into(), "Depot on Quay St.".into()]).dates(vec!["Dec 1".into(), "Dec 5".into()]).deadlines(vec![0.0, 0.0]))))
}

#[test]
fn public_notice_overrides_copy() {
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
