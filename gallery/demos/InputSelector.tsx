import { View } from "nsh";
import { InputSelector } from "ely/audio";
import { sample } from "../samples/audio";

/** 1331 InputSelector: where a track records from: the audio inputs to pick, mono or stereo, and phantom power for condenser mics. */
export function Demo() {
  return (
    <View class="gap-6">
      <InputSelector inputs={sample.inputs} notes={sample.input_notes} />
      <InputSelector inputs={sample.inputs} notes={sample.input_notes} chosen={1} variant="card" />
    </View>
  );
}
