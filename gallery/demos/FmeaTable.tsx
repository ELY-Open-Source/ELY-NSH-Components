import { View } from "nsh";
import { FmeaTable } from "ely/industry";
import { sample } from "../samples/industry";

/** 2257 FmeaTable: a failure mode and effects analysis: each failure mode with its effect, severity, occurrence and detection, the risk number worked out, and the highest risk named. */
export function Demo() {
  return (
    <View class="gap-6">
      <FmeaTable rows={sample.fmea_rows} />
      <FmeaTable rows={sample.fmea_rows} variant="ledger" />
    </View>
  );
}
