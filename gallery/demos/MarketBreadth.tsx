import { View } from "nsh";
import { MarketBreadth } from "ely/finance";

/** 0373 MarketBreadth: advancers against decliners on a split bar, new highs and lows as a gauge, the counts in a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarketBreadth values={[1843, 1176, 98, 142, 37]} />
      <MarketBreadth values={[912, 2104, 101, 21, 188]} variant="cells" size="small" />
    </View>
  );
}
