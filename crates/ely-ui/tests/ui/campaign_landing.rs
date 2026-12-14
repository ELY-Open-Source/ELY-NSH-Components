//! 0678 CampaignLanding: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{campaign_landing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campaign_landing().title("SPRING").offers(vec!["LAMPS".into()]).values(vec!["-30%".into()]).on_shop(move || said.set("shop".into()))))
}

#[test]
fn campaign_landing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-30%").unwrap(), "missing {}; on screen: {:?}", "text:-30%", app.screen().texts());
    app.press("text:SHOP CAMPAIGN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shop").unwrap(), "missing {}; on screen: {:?}", "text:said:shop", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_ENDS".into(), "QV0S0".into()), ("CL_NO_PHOTO".into(), "QV1S0".into()), ("CL_OFFERS".into(), "QV2S0".into()), ("CL_OVER".into(), "QV3S0".into()), ("CL_SHOP".into(), "QV4S0".into()), ("CL_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campaign_landing().title("SPRING").offers(vec!["LAMPS".into()]).values(vec!["-30%".into()]).on_shop(move || said.set("shop".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campaign_landing().title("SPRING").offers(vec!["LAMPS".into()]).values(vec!["-30%".into()]).on_shop(move || said.set("shop".into()))))
}

#[test]
fn campaign_landing_overrides_copy() {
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
