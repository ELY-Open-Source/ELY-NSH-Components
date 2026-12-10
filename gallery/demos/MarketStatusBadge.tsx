import { View } from "nsh";
import { MarketStatusBadge } from "ely/finance";
import { sample } from "../samples/finance";

/** 0378 MarketStatusBadge: the session's state on a lamp and badge with a countdown to the next open or close. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarketStatusBadge market={sample.exchange} open next={Date.now() + 3 * 3600e3 + 12 * 60e3} />
      <MarketStatusBadge market={sample.exchange} next={Date.now() + 14 * 3600e3} variant="segments" size="small" />
    </View>
  );
}
