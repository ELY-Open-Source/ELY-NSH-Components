import { View } from "nsh";
import { AtRiskStudents } from "ely/education";
import { sample } from "../samples/education";

/** 1034 AtRiskStudents: students who may fall behind: a filter by risk level, a table of each with their risk score and why, and a key to alert the student's advisor about the one chosen. */
export function Demo() {
  return (
    <View class="gap-6">
      <AtRiskStudents rows={sample.risk_rows} levels={sample.risk_levels} />
      <AtRiskStudents rows={sample.risk_rows} levels={sample.risk_levels} variant="ledger" />
    </View>
  );
}
