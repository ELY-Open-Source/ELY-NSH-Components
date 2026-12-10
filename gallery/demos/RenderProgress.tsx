import { View } from "nsh";
import { RenderProgress } from "ely/video";
import { sample } from "../samples/video";

/** 1477 RenderProgress: one render running: how far it is, the frame, speed, time spent and time left, and a key to cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <RenderProgress progress={42} figures={sample.render_figures} />
      <RenderProgress progress={88} figures={sample.render_figures} variant="segments" />
    </View>
  );
}
