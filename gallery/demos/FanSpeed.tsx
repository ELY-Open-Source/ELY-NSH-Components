import { View } from "nsh";
import { FanSpeed } from "ely/home";

/** 1507 FanSpeed: a fan: the speed on a stepped knob, and a chip to swing it side to side. */
export function Demo() {
  return (
    <View class="gap-6">
      <FanSpeed speed={2} />
      <FanSpeed speed={1} pressed variant="inverse" />
    </View>
  );
}
