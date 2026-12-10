import { View } from "nsh";
import { RegenLevel } from "ely/car";

/** 1685 RegenLevel: how hard the car brakes itself on lifting off: the level on a click knob, one-pedal driving, and the power coming back now. */
export function Demo() {
  return (
    <View class="gap-6">
      <RegenLevel level={1} power={0.4} checked />
      <RegenLevel level={2} power={0.8} variant="dot" />
    </View>
  );
}
