import { View } from "nsh";
import { MarketCalendar } from "ely/energy";
import { sample } from "../samples/energy";

/** 2369 MarketCalendar: the market calendar: auctions, gate closures and settlement runs laid out over the week, each to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarketCalendar start="2026-12-07" events={sample.market_events} />
      <MarketCalendar start="2026-12-07" events={sample.market_events} variant="day" />
    </View>
  );
}
