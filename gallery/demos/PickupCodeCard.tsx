import { View } from "nsh";
import { PickupCodeCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0662 PickupCodeCard: collecting in store: the pickup code as a QR and large digits, the store and its hours, and how long the order is held. */
export function Demo() {
  return (
    <View class="gap-6">
      <PickupCodeCard code={sample.pickup_code} store={sample.stores[0]} hours={sample.store_hours[0]} held={Date.now() + 2 * 86400e3} />
      <PickupCodeCard code={sample.pickup_code} store={sample.stores[0]} hours={sample.store_hours[0]} held={Date.now() + 2 * 86400e3} variant="accent" size="large" />
    </View>
  );
}
