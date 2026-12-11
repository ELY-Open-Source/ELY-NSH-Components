import { View } from "nsh";
import { PatrolMap } from "ely/gov";
import { sample } from "../samples/gov";

/** 2489 PatrolMap: the patrol map: the units plotted by what they are doing, a legend for the states, and each unit with its beat. */
export function Demo() {
  return (
    <View class="gap-6">
      <PatrolMap units={sample.units} beats={sample.beats} points={sample.unit_points} />
      <PatrolMap units={sample.units} beats={sample.beats} points={sample.unit_points} variant="bubble" />
    </View>
  );
}
