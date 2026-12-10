import { View } from "nsh";
import { TunerDisplay } from "ely/audio";
import { sample } from "../samples/audio";

/** 1348 TunerDisplay: a tuner: the note heard as a big figure, a needle from flat to sharp in cents, a lamp lit when in tune, and the instrument's tuning. */
export function Demo() {
  return (
    <View class="gap-6">
      <TunerDisplay note="A" cents={1} tunings={sample.tunings} />
      <TunerDisplay note="F#" cents={-18} tunings={sample.tunings} tuning={2} variant="ink" />
    </View>
  );
}
