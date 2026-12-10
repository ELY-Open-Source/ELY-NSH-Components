import { View } from "nsh";
import { AcControl } from "ely/home";

/** 1506 AcControl: the air conditioner: a power rocker, the mode, the fan speed, and the set point to scrub. */
export function Demo() {
  return (
    <View class="gap-6">
      <AcControl checked target={23} />
      <AcControl target={26} variant="ink" />
    </View>
  );
}
