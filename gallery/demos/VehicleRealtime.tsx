import { View } from "nsh";
import { VehicleRealtime } from "ely/travel";
import { sample } from "../samples/travel";

/** 1753 VehicleRealtime: a bus or train live: a LIVE tag, how far it is between stops, the next stop, the time to arrive, and how full it is. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehicleRealtime progress={45} next={sample.vehicle_next} arrives={sample.vehicle_arrives} full={0.6} />
      <VehicleRealtime progress={80} next={sample.vehicle_next} arrives={sample.vehicle_arrives} full={0.9} variant="cells" />
    </View>
  );
}
