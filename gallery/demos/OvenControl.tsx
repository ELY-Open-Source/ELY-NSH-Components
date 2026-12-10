import { View } from "nsh";
import { OvenControl } from "ely/home";

/** 1516 OvenControl: the oven: the heating mode, a dial for the temperature, and the timer. */
export function Demo() {
  return (
    <View class="gap-6">
      <OvenControl mode={1} target={180} timer="00:45" />
      <OvenControl mode={2} target={220} timer="00:15" variant="ink" />
    </View>
  );
}
