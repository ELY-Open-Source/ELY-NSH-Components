import { View } from "nsh";
import { InspectionForm } from "ely/industry";
import { sample } from "../samples/industry";

/** 2245 InspectionForm: an inspection to record: each characteristic with its nominal and tolerance and a cell for the measured value, how many are in tolerance, and a key to submit. */
export function Demo() {
  return (
    <View class="gap-6">
      <InspectionForm part="Bracket B-12" rows={sample.inspection_rows} />
      <InspectionForm part="Housing H-4" rows={sample.inspection_rows} variant="sheet" />
    </View>
  );
}
