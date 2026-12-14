//! 2162 AuctionHouse: generated from compose; renders and answers its checks.

use ely_nsh_game::{auction_house};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(auction_house().rows(vec![vec!["Ore".into(), "20".into(), "40".into(), "90".into(), "2h".into()]]).bids(vec![40.0]).coin(500.0).on_buyout(move |i: &u32| said.set(format!("buyout {i}").into())))))
}

#[test]
fn auction_house_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Ore").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BUYOUT >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buyout 0").unwrap(), "missing {}; on screen: {:?}", "text:said:buyout 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AH_BID".into(), "QV0S0".into()), ("AH_BUYOUT".into(), "QV1S0".into()), ("AH_CLEAR".into(), "QV2S0".into()), ("AH_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("AH_EMPTY".into(), "QV4S0".into()), ("AH_HINT".into(), "QV5S0".into()), ("AH_PLACE".into(), "QV6S0".into()), ("AH_SEARCH".into(), "QV7S0".into()), ("AH_SORT".into(), "QV8S0 {column}".into()), ("AH_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(auction_house().rows(vec![vec!["Ore".into(), "20".into(), "40".into(), "90".into(), "2h".into()]]).bids(vec![40.0]).coin(500.0).on_buyout(move |i: &u32| said.set(format!("buyout {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(auction_house().rows(vec![vec!["Ore".into(), "20".into(), "40".into(), "90".into(), "2h".into()]]).bids(vec![40.0]).coin(500.0).on_buyout(move |i: &u32| said.set(format!("buyout {i}").into())))))
}

#[test]
fn auction_house_overrides_copy() {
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
