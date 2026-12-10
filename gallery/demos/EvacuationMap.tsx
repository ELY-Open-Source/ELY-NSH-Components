import { View } from "nsh";
import { EvacuationMap } from "ely/industry";
import { sample } from "../samples/industry";

/** 2273 EvacuationMap: the evacuation map: the floor plan with routes, how many are inside, out and unaccounted, and each exit with its distance. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvacuationMap plan="asset:/gallery/assets/panel.png" figures={sample.evac_figures} exits={sample.exits} distances={sample.exit_distances} />
      <EvacuationMap plan="asset:/gallery/assets/panel.png" figures={sample.evac_figures} exits={sample.exits} distances={sample.exit_distances} variant="bleed" />
    </View>
  );
}
