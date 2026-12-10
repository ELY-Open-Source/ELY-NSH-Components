import { View } from "nsh";
import { LightingSettings } from "ely/car";
import { sample } from "../samples/car";

/** 1681 LightingSettings: the lights: the headlamp switch on a click knob, and the extras to turn on. */
export function Demo() {
  return (
    <View class="gap-6">
      <LightingSettings mode={2} extras={sample.light_extras} />
      <LightingSettings mode={0} extras={[]} variant="card" />
    </View>
  );
}
