import { View } from "nsh";
import { TimeStretch } from "ely/audio";
import { sample } from "../samples/audio";

/** 1340 TimeStretch: changing a clip's length without changing its pitch: the stretch ratio on a knob, the old and new tempo, and the stretch method. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimeStretch tempo={92} ratio={0.8} methods={sample.stretch_methods} />
      <TimeStretch tempo={128} ratio={1.25} methods={sample.stretch_methods} method={2} variant="frame" />
    </View>
  );
}
