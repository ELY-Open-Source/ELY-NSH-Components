import { View } from "nsh";
import { SoftSensor } from "ely/industry";
import { sample } from "../samples/industry";

/** 2293 SoftSensor: a soft sensor: its inferred value now, its past estimates plotted against the lab's results, and when the last lab sample came. */
export function Demo() {
  return (
    <View class="gap-6">
      <SoftSensor name="Melt index" value="12.4" unit="g/10 min" points={sample.soft_points} sampled="09:30" />
      <SoftSensor name="Butane in propane" value="1.82" unit="%" points={sample.soft_points} sampled="Yesterday 22:00" variant="frame" />
    </View>
  );
}
