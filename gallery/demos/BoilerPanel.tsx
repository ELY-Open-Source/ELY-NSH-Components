import { View } from "nsh";
import { BoilerPanel } from "ely/industry";

/** 2283 BoilerPanel: a boiler's panel: drum level as a lit bar, steam pressure in figures, a lamp for the flame, and a knob for the firing rate. */
export function Demo() {
  return (
    <View class="gap-6">
      <BoilerPanel level={0.55} pressure={41.2} firing={60} lit />
      <BoilerPanel level={0.2} pressure={12.4} firing={0} variant="dot" />
    </View>
  );
}
