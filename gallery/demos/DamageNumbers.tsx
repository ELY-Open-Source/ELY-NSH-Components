import { View } from "nsh";
import { DamageNumbers } from "ely/game";

/** 2079 DamageNumbers: the hits just dealt as numbers, critical ones marked in vermilion, the run of hits as bars, and the total. */
export function Demo() {
  return (
    <View class="gap-6">
      <DamageNumbers hits={[42, 38, 120, 44, 41]} crits={[2]} />
      <DamageNumbers hits={[9, 11, 10, 33]} crits={[3]} variant="line" />
    </View>
  );
}
