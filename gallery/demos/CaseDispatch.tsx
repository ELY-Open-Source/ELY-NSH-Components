import { View } from "nsh";
import { CaseDispatch } from "ely/gov";
import { sample } from "../samples/gov";

/** 2437 CaseDispatch: dispatching a city case: the waiting cases, the chosen case's details, the team to send, and a dispatch key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CaseDispatch cases={sample.city_cases} places={sample.case_places} details={sample.case_details} teams={sample.teams} />
      <CaseDispatch cases={sample.city_cases} places={sample.case_places} details={sample.case_details} teams={sample.teams} variant="index" />
    </View>
  );
}
