import { View } from "nsh";
import { WindFarmMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2324 WindFarmMap: the wind farm laid out: each turbine at its place sized by output, coloured by state, with a legend to hide a state. */
export function Demo() {
  return (
    <View class="gap-6">
      <WindFarmMap turbines={sample.turbines} />
      <WindFarmMap turbines={sample.turbines} variant="bubble" />
    </View>
  );
}
