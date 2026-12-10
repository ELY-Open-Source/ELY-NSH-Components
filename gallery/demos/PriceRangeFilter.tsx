import { View } from "nsh";
import { PriceRangeFilter } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0612 PriceRangeFilter: a price range on a two-thumbed slider over the spread of prices, its ends typed in as amounts too, both kept in step. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceRangeFilter min={0} max={600} value={[40, 320]} spread={sample.price_spread} currency="USD" />
      <PriceRangeFilter min={0} max={600} value={[120, 480]} spread={sample.price_spread} currency="USD" variant="histogram" />
    </View>
  );
}
