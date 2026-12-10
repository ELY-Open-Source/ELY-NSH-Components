import { View } from "nsh";
import { EffectsBrowser } from "ely/video";
import { sample } from "../samples/video";

/** 1420 EffectsBrowser: the effects to add: a search, the groups with their counts, and the effects in the group with what each does. */
export function Demo() {
  return (
    <View class="gap-6">
      <EffectsBrowser groups={sample.effect_groups} counts={sample.effect_counts} effects={sample.effects} details={sample.effect_details} />
      <EffectsBrowser groups={sample.effect_groups} counts={sample.effect_counts} effects={sample.effects} details={sample.effect_details} variant="open" />
    </View>
  );
}
