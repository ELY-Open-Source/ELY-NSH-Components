import { View } from "nsh";
import { ShiftLogbook } from "ely/industry";
import { sample } from "../samples/industry";

/** 2297 ShiftLogbook: the shift logbook: the shift and who leads it, each entry along the shift, and a box to write the next entry. */
export function Demo() {
  return (
    <View class="gap-6">
      <ShiftLogbook shift="Night shift" lead="A. Novak" entries={sample.log_entries} times={sample.log_times} authors={sample.log_authors} />
      <ShiftLogbook shift="Day shift" lead="K. Imai" entries={sample.log_entries} times={sample.log_times} authors={sample.log_authors} variant="ledger" />
    </View>
  );
}
