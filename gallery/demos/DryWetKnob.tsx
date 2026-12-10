import { View } from "nsh";
import { DryWetKnob } from "ely/audio";

/** 1365 DryWetKnob: the balance between the untouched and the processed sound: a fader from dry to wet with a smooth or sharp curve, and the two shares as figures. */
export function Demo() {
  return (
    <View class="gap-6">
      <DryWetKnob mix={0.3} />
      <DryWetKnob mix={0.75} curve={1} variant="plate" />
    </View>
  );
}
