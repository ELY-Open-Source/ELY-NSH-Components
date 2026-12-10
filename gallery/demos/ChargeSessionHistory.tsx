import { View } from "nsh";
import { ChargeSessionHistory } from "ely/car";
import { sample } from "../samples/car";

/** 1699 ChargeSessionHistory: past charging sessions in a table of date, place, energy and cost, a page at a time. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargeSessionHistory rows={sample.session_rows} page={1} pages={4} />
      <ChargeSessionHistory rows={sample.session_rows} page={2} pages={4} variant="ledger" />
    </View>
  );
}
