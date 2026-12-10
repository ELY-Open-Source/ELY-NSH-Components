import { View } from "nsh";
import { DeliveryWindowPicker } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0790 DeliveryWindowPicker: picking when to receive a parcel: day and time window on wheels, the fee for that window shown, chosen with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeliveryWindowPicker days={sample.days} windows={sample.delivery_windows} fees={[0, 0, 29, 49]} currency="NOK" />
      <DeliveryWindowPicker days={sample.days} windows={sample.delivery_windows} fees={[0, 0, 29, 49]} currency="NOK" variant="flat" />
    </View>
  );
}
