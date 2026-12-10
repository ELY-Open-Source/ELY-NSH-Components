import { View } from "nsh";
import { ScheduledTransfers } from "ely/banking";
import { sample } from "../samples/banking";

/** 0499 ScheduledTransfers: scheduled transfers on a calendar: a picked day lists what leaves on it; one is opened by its row. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScheduledTransfers rows={sample.scheduled} value="2026-04-12" />
      <ScheduledTransfers rows={sample.scheduled} value="2026-04-15" variant="plain" />
    </View>
  );
}
