import { View } from "nsh";
import { TransientShaper } from "ely/audio";
import { sample } from "../samples/audio";

/** 1364 TransientShaper: a transient shaper: the hit's wave, knobs to push or soften its attack and its tail, and the change in words. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransientShaper peaks={sample.snare_peaks} duration={0.6} attack={30} sustain={-20} />
      <TransientShaper peaks={sample.snare_peaks} duration={0.6} attack={-40} sustain={50} variant="ink" />
    </View>
  );
}
