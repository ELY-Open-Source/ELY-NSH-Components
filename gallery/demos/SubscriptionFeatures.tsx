import { View } from "nsh";
import { SubscriptionFeatures } from "ely/car";
import { sample } from "../samples/car";

/** 1726 SubscriptionFeatures: features bought by subscription, each with its price and whether it is on, on trial or off, and a key to subscribe. */
export function Demo() {
  return (
    <View class="gap-6">
      <SubscriptionFeatures features={sample.features} prices={sample.feature_prices} states={[2, 1, 0]} />
      <SubscriptionFeatures features={sample.features} prices={sample.feature_prices} states={[2, 1, 0]} variant="ink" />
    </View>
  );
}
