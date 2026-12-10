import { View } from "nsh";
import { EditorialWorkflow } from "ely/media";
import { sample } from "../samples/media";

/** 2054 EditorialWorkflow: where a story stands on its way out: draft, edit, legal, copy and publish as steps, who holds it now, the history of hand-offs, and keys to pass it on or send it back. */
export function Demo() {
  return (
    <View class="gap-6">
      <EditorialWorkflow stage={1} holders={sample.editors} times={sample.stage_times} />
      <EditorialWorkflow stage={3} holders={sample.editors} times={sample.stage_times} variant="ledger" />
    </View>
  );
}
