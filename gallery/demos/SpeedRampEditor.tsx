import { View } from "nsh";
import { SpeedRampEditor } from "ely/video";

/** 1396 SpeedRampEditor: a clip's speed over its length as a curve to shape, the new length, and chips for frame blending and keeping the pitch. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpeedRampEditor points={[0, 0.5, 0.4, 0.5, 0.5, 0.15, 0.7, 0.5, 1, 0.5]} seconds={8} />
      <SpeedRampEditor points={[0, 0.5, 1, 1]} seconds={8} variant="dots" />
    </View>
  );
}
