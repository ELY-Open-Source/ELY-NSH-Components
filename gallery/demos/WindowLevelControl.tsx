import { View } from "nsh";
import { WindowLevelControl } from "ely/medical";

/** 0882 WindowLevelControl: setting the image window and level: a two-ring knob, the outer ring the window width and the cap the level, presets for soft tissue, lung, bone and brain, and the numbers read back. */
export function Demo() {
  return (
    <View class="gap-6">
      <WindowLevelControl />
      <WindowLevelControl variant="inverse" size="large" />
    </View>
  );
}
