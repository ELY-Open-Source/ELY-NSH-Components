import { View } from "nsh";
import { PainScaleInput } from "ely/medical";
import { sample } from "../samples/medical";

/** 0868 PainScaleInput: a pain score from 0 to 10 on stepped slider, the words for that band under it, where it hurts picked as chips, and a key to record it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PainScaleInput places={sample.pain_places} />
      <PainScaleInput places={sample.pain_places} variant="bar" size="large" />
    </View>
  );
}
