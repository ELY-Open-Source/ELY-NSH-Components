import { View } from "nsh";
import { RemoteClimate } from "ely/car";
import { sample } from "../samples/car";

/** 1712 RemoteClimate: cooling or warming the car before getting in: a power key, the temperature to step, and extras to add. */
export function Demo() {
  return (
    <View class="gap-6">
      <RemoteClimate checked celsius={21} extras={sample.climate_extras} />
      <RemoteClimate celsius={18} extras={[]} variant="accent" />
    </View>
  );
}
