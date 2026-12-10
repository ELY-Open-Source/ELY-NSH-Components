import { View } from "nsh";
import { DoseSchedule } from "ely/medical";
import { sample } from "../samples/medical";

/** 0895 DoseSchedule: the day's doses as a grid: each medicine in a row against morning, midday, evening and night, the tablets in each cell shaded by count. */
export function Demo() {
  return (
    <View class="gap-6">
      <DoseSchedule medicines={sample.meds.slice(0, 4)} doses={sample.dose_grid} />
      <DoseSchedule medicines={sample.meds.slice(0, 4)} doses={sample.dose_grid} variant="dots" />
    </View>
  );
}
