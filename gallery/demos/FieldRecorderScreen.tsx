import { View } from "nsh";
import { FieldRecorderScreen } from "ely/audio";
import { sample } from "../samples/audio";

/** 1347 FieldRecorderScreen: the screen of a handheld recorder: the file, format and time on a small LCD, the input levels, the battery, and a record lamp. */
export function Demo() {
  return (
    <View class="gap-6">
      <FieldRecorderScreen lines={sample.recorder_lines} levels={[-14, -16]} battery={0.7} playing />
      <FieldRecorderScreen lines={sample.recorder_lines} levels={[-30, -28]} battery={0.15} variant="reflective" />
    </View>
  );
}
