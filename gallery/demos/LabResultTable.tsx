import { View } from "nsh";
import { LabResultTable } from "ely/medical";
import { sample } from "../samples/medical";

/** 0876 LabResultTable: a set of lab results: how many in all and how many high or low on a strip, a switch to show only those out of range, and test, value, unit, range and flag in rows. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabResultTable rows={sample.result_rows} />
      <LabResultTable rows={sample.result_rows} variant="striped" />
    </View>
  );
}
