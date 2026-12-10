import { View } from "nsh";
import { IncidentInvestigation } from "ely/industry";
import { sample } from "../samples/industry";

/** 2271 IncidentInvestigation: investigating an incident: what happened, when, where and who was there, the chain of whys to fill in, and the root cause found. */
export function Demo() {
  return (
    <View class="gap-6">
      <IncidentInvestigation title="Hand cut at press 4" facts={sample.incident_facts} whys={sample.whys} />
      <IncidentInvestigation title="Forklift near collision" facts={sample.incident_facts} whys={sample.whys} variant="rows" />
    </View>
  );
}
