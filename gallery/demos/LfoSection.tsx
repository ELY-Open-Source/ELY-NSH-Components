import { View } from "nsh";
import { LfoSection } from "ely/audio";
import { sample } from "../samples/audio";

/** 1316 LfoSection: a low-frequency oscillator: its shape on a small screen with rate, depth and sync, the setting it moves, and retrigger on each note. */
export function Demo() {
  return (
    <View class="gap-6">
      <LfoSection shapes={sample.lfo_shapes} values={[2.5, 0.4]} targets={sample.mod_targets} />
      <LfoSection shapes={sample.lfo_shapes} shape={2} values={[0.5, 0.8]} targets={sample.mod_targets} target={1} variant="outline" />
    </View>
  );
}
