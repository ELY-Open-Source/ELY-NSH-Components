import { View } from "nsh";
import { ShipmentTracker } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0649 ShipmentTracker: a parcel's journey as stops from packed to delivered, the carrier and tracking number with a copy key, the expected day and a lamp while it moves. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShipmentTracker stage={2} carrier={sample.carrier} number={sample.tracking} eta={sample.ship_windows[0]} />
      <ShipmentTracker stage={4} carrier={sample.carrier} number={sample.tracking} eta={sample.ship_windows[0]} variant="numbered" size="large" />
    </View>
  );
}
