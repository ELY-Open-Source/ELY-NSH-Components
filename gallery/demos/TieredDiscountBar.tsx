import { View } from "nsh";
import { TieredDiscountBar } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0680 TieredDiscountBar: spend-more-save-more: a bar of the subtotal against the top tier, each tier a lamp that lights when reached, and what the next one needs. */
export function Demo() {
  return (
    <View class="gap-6">
      <TieredDiscountBar subtotal={72} thresholds={[50, 100, 200]} rewards={sample.tier_rewards} currency="USD" />
      <TieredDiscountBar subtotal={160} thresholds={[50, 100, 200]} rewards={sample.tier_rewards} currency="USD" variant="cells" />
    </View>
  );
}
