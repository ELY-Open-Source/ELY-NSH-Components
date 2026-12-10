import { View } from "nsh";
import { SpeedControl } from "ely/media";

/** 2000 SpeedControl: how fast an episode plays: the rate from half to double, and switches to trim silences and lift voices. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpeedControl rate={1.25} trim={true} />
      <SpeedControl rate={1.5} boost={true} variant="ruler" />
    </View>
  );
}
