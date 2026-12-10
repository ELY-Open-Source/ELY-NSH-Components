import { View } from "nsh";
import { CalibrationRecord } from "ely/industry";
import { sample } from "../samples/industry";

/** 2217 CalibrationRecord: an instrument's calibration: what it is and when it is next due, readings as found and as left at each test point, and whether it passed. */
export function Demo() {
  return (
    <View class="gap-6">
      <CalibrationRecord instrument="PT-114 Pressure" terms={sample.cal_terms} details={sample.cal_details} rows={sample.cal_rows} verified />
      <CalibrationRecord instrument="TT-201 Temperature" terms={sample.cal_terms} details={sample.cal_details} rows={sample.cal_rows} variant="ledger" />
    </View>
  );
}
