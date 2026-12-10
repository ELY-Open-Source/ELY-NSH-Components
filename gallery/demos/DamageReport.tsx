import { View } from "nsh";
import { DamageReport } from "ely/travel";
import { sample } from "../samples/travel";

/** 1782 DamageReport: reporting damage: the parts hit as chips, how bad it is, photos attached, a line on what happened, and a key to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <DamageReport parts={sample.damage_parts} files={sample.damage_files} sizes={sample.damage_sizes} />
      <DamageReport parts={[]} files={[]} sizes={[]} variant="accent" />
    </View>
  );
}
