import { View } from "nsh";
import { FlangerPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1359 FlangerPanel: a flanger: the sweep on a moving scope, delay and feedback on a double knob, and flipping the feedback negative. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlangerPanel samples={sample.sweep_wave} rate={0.25} delay={0.3} feedback={0.6} />
      <FlangerPanel samples={sample.sweep_wave} rate={0.5} delay={0.6} feedback={0.8} checked variant="inverse" />
    </View>
  );
}
