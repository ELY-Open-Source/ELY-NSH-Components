import { View } from "nsh";
import { LiveShipmentMap } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0707 LiveShipmentMap: the parcel's route as dots on a plotted plane, the truck's position marked apart, with its speed and arrival on readouts beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveShipmentMap route={sample.route} at={3} speed={72} eta={sample.eta} />
      <LiveShipmentMap route={sample.route} at={3} speed={72} eta={sample.eta} variant="bubble" />
    </View>
  );
}
