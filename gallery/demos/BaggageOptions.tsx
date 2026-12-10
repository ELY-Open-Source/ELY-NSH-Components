import { View } from "nsh";
import { BaggageOptions } from "ely/travel";
import { sample } from "../samples/travel";

/** 1790 BaggageOptions: bags to add: each bag as a card with its size and price, the size limits as plates, and a note on the weigh-in. */
export function Demo() {
  return (
    <View class="gap-6">
      <BaggageOptions bags={sample.bags} sizes={sample.bag_sizes} prices={sample.bag_prices} value={sample.bags_added} />
      <BaggageOptions bags={sample.bags} sizes={sample.bag_sizes} prices={sample.bag_prices} value={[]} variant="list" />
    </View>
  );
}
