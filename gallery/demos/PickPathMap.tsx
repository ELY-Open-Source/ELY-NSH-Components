import { View } from "nsh";
import { PickPathMap } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0728 PickPathMap: the shortest walk through a pick: the stops plotted on the floor, the stops in walking order, and the stops, metres and minutes as readings. */
export function Demo() {
  return (
    <View class="gap-6">
      <PickPathMap stops={sample.pick_bins} points={sample.pick_points} values={sample.path_values} />
      <PickPathMap stops={sample.pick_bins} points={sample.pick_points} values={sample.path_values} variant="bubble" />
    </View>
  );
}
