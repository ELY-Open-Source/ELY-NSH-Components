import { View } from "nsh";
import { ClipPlayback } from "ely/home";
import { sample } from "../samples/home";

/** 1554 ClipPlayback: a recorded clip: the player with its notes on the rail, when it was taken, and a key to save it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClipPlayback src="asset:/gallery/assets/scope.mp4" title="Porch · motion" taken="Today 08:12" cues={sample.clip_cues} times={sample.clip_times} />
      <ClipPlayback src="asset:/gallery/assets/scope.mp4" title="Garage · person" taken="Yesterday 22:40" cues={sample.clip_cues} times={sample.clip_times} variant="theater" />
    </View>
  );
}
