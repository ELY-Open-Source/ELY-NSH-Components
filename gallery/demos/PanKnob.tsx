import { View } from "nsh";
import { PanKnob } from "ely/audio";
import { sample } from "../samples/audio";

/** 1294 PanKnob: where a sound sits left to right: the pan knob, the position as L, C or R with a number, and a key to center it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PanKnob name={sample.mix_channels[0]} value={-0.3} />
      <PanKnob name={sample.mix_channels[1]} value={0.45} variant="inverse" />
    </View>
  );
}
