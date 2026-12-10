import { View } from "nsh";
import { FadeHandles } from "ely/audio";
import { sample } from "../samples/audio";

/** 1339 FadeHandles: fades at a clip's ends: the clip's wave, the fade in and fade out lengths on two sliders, and the fade curve shape. */
export function Demo() {
  return (
    <View class="gap-6">
      <FadeHandles peaks={sample.vocal_peaks} duration={8} fades={[150, 900]} />
      <FadeHandles peaks={sample.vocal_peaks} duration={8} fades={[20, 2400]} variant="ink" />
    </View>
  );
}
