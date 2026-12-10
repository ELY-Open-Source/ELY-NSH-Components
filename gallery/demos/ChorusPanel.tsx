import { View } from "nsh";
import { ChorusPanel } from "ely/audio";

/** 1357 ChorusPanel: a chorus: the wobble's shape, rate and depth, the number of voices, and the mix. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChorusPanel motion={[0.8, 0.4]} mix={0.35} />
      <ChorusPanel shape={1} motion={[2.4, 0.7]} voices={2} mix={0.5} variant="outline" />
    </View>
  );
}
