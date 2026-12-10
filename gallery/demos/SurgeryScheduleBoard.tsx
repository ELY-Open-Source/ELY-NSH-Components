import { View } from "nsh";
import { SurgeryScheduleBoard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0872 SurgeryScheduleBoard: the operating theatre's day: each case as a bar from its start hour for its length, the current hour marked, theatres picked one at a time, and a case opening its detail. */
export function Demo() {
  return (
    <View class="gap-6">
      <SurgeryScheduleBoard theatres={sample.theatres} cases={sample.or_cases} now={11} />
      <SurgeryScheduleBoard theatres={sample.theatres} cases={sample.or_cases} now={0} variant="ruled" />
    </View>
  );
}
