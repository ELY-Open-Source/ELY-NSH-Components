import { View } from "nsh";
import { BlurPanel } from "ely/video";

/** 1423 BlurPanel: the blur: its kind, knobs for the radius and angle, and a chip to repeat the edges. */
export function Demo() {
  return (
    <View class="gap-6">
      <BlurPanel radius={12} angle={0} />
      <BlurPanel radius={40} angle={30} variant="inverse" />
    </View>
  );
}
