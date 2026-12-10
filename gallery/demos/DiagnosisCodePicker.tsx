import { View } from "nsh";
import { DiagnosisCodePicker } from "ely/medical";
import { sample } from "../samples/medical";

/** 0861 DiagnosisCodePicker: coding a visit: codes found by code or words in a table, each picked code added as a tag that can be dropped, the first one marked primary. */
export function Demo() {
  return (
    <View class="gap-6">
      <DiagnosisCodePicker codes={sample.dx_codes} />
      <DiagnosisCodePicker codes={sample.dx_codes} variant="ledger" />
    </View>
  );
}
