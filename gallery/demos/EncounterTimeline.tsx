import { View } from "nsh";
import { EncounterTimeline } from "ely/medical";
import { sample } from "../samples/medical";

/** 0856 EncounterTimeline: a patient's encounters on a rail, oldest first, narrowed to visits, admissions or notes, each opening to its detail, with the current stay marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <EncounterTimeline events={sample.encounters} times={sample.encounter_times} details={sample.encounter_details} kinds={[0, 0, 1, 2, 1]} />
      <EncounterTimeline events={sample.encounters} times={sample.encounter_times} details={sample.encounter_details} kinds={[0, 0, 1, 2, 1]} variant="ledger" />
    </View>
  );
}
