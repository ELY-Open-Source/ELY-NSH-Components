import { View } from "nsh";
import { FleetMap } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0764 FleetMap: the fleet on a plotted plane coloured by state, a strip that narrows to moving, idle or stopped with counts, and the vehicles in that state listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <FleetMap vehicles={sample.vehicles} states={[0, 0, 1, 2, 0, 1]} places={sample.fleet_places} />
      <FleetMap vehicles={sample.vehicles} states={[0, 0, 1, 2, 0, 1]} places={sample.fleet_places} variant="bubble" />
    </View>
  );
}
