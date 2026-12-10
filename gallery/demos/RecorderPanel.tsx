import { View } from "nsh";
import { RecorderPanel } from "ely/audio";
import { sample } from "../samples/audio";

/** 1330 RecorderPanel: a recorder: the take name, record and stop keys, the tape count, the input levels, and a lamp lit while recording. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecorderPanel take={sample.take_names[2]} inputs={sample.inputs} levels={sample.input_levels} position={312} />
      <RecorderPanel take={sample.take_names[0]} inputs={sample.inputs} levels={sample.input_levels} variant="strip" />
    </View>
  );
}
