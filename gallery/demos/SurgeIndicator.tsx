import { View } from "nsh";
import { SurgeIndicator } from "ely/travel";
import { sample } from "../samples/travel";

/** 1747 SurgeIndicator: busy pricing: the multiplier on a gauge, why prices are up, how demand has moved, and a key to be told when it falls. */
export function Demo() {
  return (
    <View class="gap-6">
      <SurgeIndicator value={1.6} demand={sample.surge_demand} />
      <SurgeIndicator value={2.4} demand={sample.surge_demand} variant="meter" />
    </View>
  );
}
