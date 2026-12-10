import { View } from "nsh";
import { RepairHistory } from "ely/industry";
import { sample } from "../samples/industry";

/** 2220 RepairHistory: what has been done to an asset: each repair with its date and the work done, on a rail with the latest marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <RepairHistory repairs={sample.repairs} dates={sample.repair_dates} notes={sample.repair_notes} />
      <RepairHistory repairs={sample.repairs} dates={sample.repair_dates} notes={sample.repair_notes} variant="ledger" />
    </View>
  );
}
