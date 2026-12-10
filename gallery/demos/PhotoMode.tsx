import { View } from "nsh";
import { PhotoMode } from "ely/game";
import { sample } from "../samples/game";

/** 2108 PhotoMode: photo mode: the frame as it will be taken, field of view, exposure and focus on sliders, a filter, a grid to frame by, and the capture key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PhotoMode frame={sample.frame} fov={60} exposure={0.3} focus={4} />
      <PhotoMode frame={sample.frame} fov={35} exposure={-0.7} focus={12} filter={2} variant="bare" />
    </View>
  );
}
