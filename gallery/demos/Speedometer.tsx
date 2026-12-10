import { View } from "nsh";
import { Speedometer } from "ely/car";

/** 1615 Speedometer: the road speed on a dial that sweeps to each reading, with the same speed in digits under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <Speedometer speed={88} max={200} />
      <Speedometer speed={42} max={160} variant="meter" />
    </View>
  );
}
