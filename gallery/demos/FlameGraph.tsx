import { View } from "nsh";
import { FlameGraph } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1213 FlameGraph: where time goes in a profile: a trail of the frames zoomed into, the frames under the current one as tiles sized by time, and the same frames as a list to zoom further. */
export function Demo() {
  return (
    <View class="gap-6">
      <FlameGraph frames={sample.flame_frames} depths={sample.flame_depths} millis={sample.flame_millis} />
      <FlameGraph frames={sample.flame_frames} depths={sample.flame_depths} millis={sample.flame_millis} variant="outline" />
    </View>
  );
}
