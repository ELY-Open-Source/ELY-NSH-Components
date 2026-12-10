import { View } from "nsh";
import { CompassControl } from "ely/travel";

/** 1808 CompassControl: which way the map faces: the heading lit on a ring of lamps, north up or heading up, and a key to turn north up again. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompassControl heading={42} />
      <CompassControl heading={270} mode={1} variant="ink" />
    </View>
  );
}
