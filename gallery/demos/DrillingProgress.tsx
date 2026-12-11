import { View } from "nsh";
import { DrillingProgress } from "ely/energy";
import { sample } from "../samples/energy";

/** 2397 DrillingProgress: drilling a well: the hole section reached, the bit depth now, and the depth drilled against the plan by day. */
export function Demo() {
  return (
    <View class="gap-6">
      <DrillingProgress section={2} depth="3412" days={sample.drill_days} depths={sample.drill_depths} />
      <DrillingProgress section={3} depth="4870" days={sample.drill_days} depths={sample.drill_depths} variant="numbered" />
    </View>
  );
}
