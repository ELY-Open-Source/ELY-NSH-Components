import { View } from "nsh";
import { IncidentReview } from "ely/ai";
import { sample } from "../samples/ai";

/** 2639 IncidentReview: reviewing an AI incident: the incident and its severity, what happened when, the follow-up actions to tick, and the lessons written down. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentReview title={sample.inc_title} severity="SEV-2" events={sample.inc_events} times={sample.inc_times} actions={sample.inc_actions} done={sample.inc_done} />
      <IncidentReview title={sample.inc_title} severity="SEV-2" events={sample.inc_events} times={sample.inc_times} actions={sample.inc_actions} done={sample.inc_done} variant="ledger" />
    </View>
  );
}
