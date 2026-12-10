//! 2162 AuctionHouse: generated from compose; renders and answers its checks.

use ely_game::{auction_house};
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
