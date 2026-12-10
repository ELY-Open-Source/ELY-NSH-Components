import { View } from "nsh";
import { SampleEditor } from "ely/audio";
import { sample } from "../samples/audio";

/** 1336 SampleEditor: editing one sample: its name and length, the waveform to select on, the edit tools, and the selection's start, end and length. */
export function Demo() {
  return (
    <View class="gap-6">
      <SampleEditor name={sample.sample_names[0]} peaks={sample.vocal_peaks} duration={3.2} />
      <SampleEditor name={sample.sample_names[1]} peaks={sample.vocal_peaks} duration={1.4} variant="keys" />
    </View>
  );
}
