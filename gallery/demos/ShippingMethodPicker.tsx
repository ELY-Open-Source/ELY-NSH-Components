import { View } from "nsh";
import { ShippingMethodPicker } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0636 ShippingMethodPicker: how to ship, picked from rows with when each arrives and what it costs, and a countdown to the cut-off for next-day. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShippingMethodPicker methods={sample.ship_methods} windows={sample.ship_windows} prices={sample.ship_prices} cutoff={Date.now() + 3 * 3600e3} />
      <ShippingMethodPicker methods={sample.ship_methods} windows={sample.ship_windows} prices={sample.ship_prices} cutoff={Date.now() + 3 * 3600e3} value={1} variant="card" />
    </View>
  );
}
