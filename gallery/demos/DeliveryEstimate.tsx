import { View } from "nsh";
import { DeliveryEstimate } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0596 DeliveryEstimate: a postcode field that, once checked, lists each delivery method beside the window it arrives in. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliveryEstimate code="98101" methods={sample.ship_methods} windows={sample.ship_windows} />
      <DeliveryEstimate methods={sample.ship_methods} windows={sample.ship_windows} variant="cells" size="large" />
    </View>
  );
}
