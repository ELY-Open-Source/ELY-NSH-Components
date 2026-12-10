import { View } from "nsh";
import { WiperSettings } from "ely/car";

/** 1682 WiperSettings: the wipers: the speed on a click knob, how keen the rain sensor is, and a key to wash the screen. */
export function Demo() {
  return (
    <View class="gap-6">
      <WiperSettings speed={1} sensitivity={3} />
      <WiperSettings speed={3} sensitivity={5} variant="inverse" />
    </View>
  );
}
