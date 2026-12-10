import { View } from "nsh";
import { AlertList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0461 AlertList: price alerts as rows that swipe to pause, share or delete, a deleted one undoable for a moment. */
export function Demo() {
  return (
    <View class="gap-6">
      <AlertList alerts={sample.alerts} states={sample.alert_states} />
      <AlertList alerts={sample.alerts} states={sample.alert_states} variant="plates" />
    </View>
  );
}
