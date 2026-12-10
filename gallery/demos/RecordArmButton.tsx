import { View } from "nsh";
import { RecordArmButton } from "ely/audio";
import { sample } from "../samples/audio";

/** 1286 RecordArmButton: arming a track to record: the arm key with its state word, a lamp lit while armed, and the input the track records from. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecordArmButton track={sample.song_tracks[2]} input={sample.inputs[0]} checked />
      <RecordArmButton track={sample.song_tracks[1]} input={sample.inputs[1]} variant="signal" />
    </View>
  );
}
