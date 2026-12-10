import { View } from "nsh";
import { CapaTracker } from "ely/industry";
import { sample } from "../samples/industry";

/** 2248 CapaTracker: corrective and preventive actions: open, overdue and closed as tabs with counts, and each action's number, problem, owner and due date in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <CapaTracker rows={sample.capas} counts={sample.capa_counts} view={0} />
      <CapaTracker rows={sample.capas} counts={sample.capa_counts} view={1} variant="open" />
    </View>
  );
}
