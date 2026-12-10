import { View } from "nsh";
import { KeyframeLane } from "ely/video";
import { sample } from "../samples/video";

/** 1397 KeyframeLane: keyframes for one setting: the setting to show, its value over the clip as a line, and keys to step between keyframes or add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <KeyframeLane parameters={sample.key_parameters} values={sample.key_values} times={sample.key_times} />
      <KeyframeLane parameters={sample.key_parameters} values={sample.key_values} times={sample.key_times} variant="area" />
    </View>
  );
}
