import { View } from "nsh";
import { SubscriptionTierCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0466 SubscriptionTierCard: market data plans: monthly or yearly billing, each tier with its price and what it includes, the chosen one subscribed. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubscriptionTierCard prices={sample.tier_prices} />
      <SubscriptionTierCard prices={sample.tier_prices} value={1} variant="list" />
    </View>
  );
}
