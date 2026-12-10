import { View } from "nsh";
import { ChargerMap } from "ely/car";
import { sample } from "../samples/car";

/** 1695 ChargerMap: chargers around the car plotted by where they are, each dot sized by its power, filtered by kind. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargerMap points={sample.charger_points} filter={0} />
      <ChargerMap points={sample.charger_points} filter={1} variant="bubble" />
    </View>
  );
}
