import { View } from "nsh";
import { IncidentCommand } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1209 IncidentCommand: the room for a live incident: its title and severity, who holds the commander, comms and ops roles, the task checklist, the running log of updates, and a hold key to resolve it. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentCommand title={sample.incident_title} severity={1} roles={sample.incident_roles} tasks={sample.incident_tasks} authors={sample.review_authors} updates={sample.incident_updates} times={sample.review_times} />
      <IncidentCommand title={sample.incident_title} severity={3} roles={sample.incident_roles} tasks={sample.incident_tasks} authors={sample.review_authors} updates={sample.incident_updates} times={sample.review_times} variant="margin" />
    </View>
  );
}
