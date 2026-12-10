import { View } from "nsh";
import { UtilityMeters } from "ely/industry";
import { sample } from "../samples/industry";

/** 2286 UtilityMeters: the monthly utility meter readings: each meter with its last and new reading to type in, the use between them, and the month's total. */
export function Demo() {
  return (
    <View class="gap-6">
      <UtilityMeters rows={sample.meter_rows} total="48 210 kWh" />
      <UtilityMeters rows={sample.meter_rows} total="48 210 kWh" variant="sheet" />
    </View>
  );
}
