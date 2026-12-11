import { View } from "nsh";
import { TransitFleet } from "ely/gov";
import { sample } from "../samples/gov";

/** 2477 TransitFleet: the bus fleet: on time, late and out of service as tabs with their counts, and the buses in the chosen state with route and delay. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransitFleet buses={sample.buses} routes={sample.bus_routes} states={[0, 1, 0, 2, 0, 1]} delays={sample.bus_delays} />
      <TransitFleet buses={sample.buses} routes={sample.bus_routes} states={[0, 1, 0, 2, 0, 1]} delays={sample.bus_delays} variant="index" />
    </View>
  );
}
