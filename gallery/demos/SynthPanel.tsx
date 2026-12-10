import { View } from "nsh";
import { SynthPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1311 SynthPanel: a synth's front panel: the patch name on a small screen, a knob per main control with its name, and a keyboard to play it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SynthPanel patch={sample.patch_names[0]} controls={sample.synth_controls} values={sample.synth_values} octave={3} />
      <SynthPanel patch={sample.patch_names[1]} controls={sample.synth_controls} values={sample.synth_values} octave={2} variant="ink" />
    </View>
  );
}
