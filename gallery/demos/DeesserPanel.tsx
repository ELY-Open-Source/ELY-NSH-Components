import { View } from "nsh";
import { DeesserPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1355 DeesserPanel: a de-esser: the spectrum where the hiss sits, the frequency it listens at, how much it cuts, and a key to hear only what it cuts. */
export function Demo() {
  return (
    <View class="gap-6">
      <DeesserPanel spectrum={sample.vocal_spectrum} frequency={6500} amount={0.4} />
      <DeesserPanel spectrum={sample.vocal_spectrum} frequency={8200} amount={0.7} pressed variant="outline" />
    </View>
  );
}
