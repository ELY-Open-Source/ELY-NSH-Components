import { View } from "nsh";
import { SubscriptionOrderCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0663 SubscriptionOrderCard: a repeat order: what comes and when next, how often picked on a segment, and keys to skip the next one or pause the lot. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubscriptionOrderCard product={sample.subscription} next={sample.ship_windows[0]} frequency={1} />
      <SubscriptionOrderCard product={sample.subscription} next={sample.ship_windows[0]} frequency={2} variant="rail" />
    </View>
  );
}
