import { View } from "nsh";
import { CrossfadeSetting } from "ely/audio";

/** 1376 CrossfadeSetting: blending one track into the next: a switch to turn it on, the blend length in seconds, and the blend curve. */
export function Demo() {
  return (
    <View class="gap-6">
      <CrossfadeSetting checked seconds={6} />
      <CrossfadeSetting seconds={3} curve={1} variant="steps" />
    </View>
  );
}
