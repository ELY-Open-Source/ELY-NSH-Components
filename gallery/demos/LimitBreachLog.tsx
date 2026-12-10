import { View } from "nsh";
import { LimitBreachLog } from "ely/finance";
import { sample } from "../samples/finance";

/** 0451 LimitBreachLog: limit breaches as a following log, filtered by severity, paused when scrolled back. */
export function Demo() {
  return (
    <View class="gap-6">
      <LimitBreachLog lines={sample.breaches} />
      <LimitBreachLog lines={sample.breaches} variant="bare" />
    </View>
  );
}
