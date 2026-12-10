import { View } from "nsh";
import { ReportUserFlow } from "ely/social";
import { sample } from "../samples/social";

/** 1943 ReportUserFlow: reporting a person in steps: why, what happened, whether to block them too, then send; the step track above and back and next below. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReportUserFlow name={sample.blocked[0]} />
      <ReportUserFlow name={sample.people[3]} variant="numbered" />
    </View>
  );
}
