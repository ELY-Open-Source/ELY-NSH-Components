import { View } from "nsh";
import { StereoWidthControl } from "ely/audio";

/** 1303 StereoWidthControl: how wide a sound spreads: a width knob from mono to double, the width as a figure, a key to check in mono, and the side level as LEDs. */
export function Demo() {
  return (
    <View class="gap-6">
      <StereoWidthControl width={120} side={0.45} />
      <StereoWidthControl width={60} side={0.2} variant="inverse" />
    </View>
  );
}
