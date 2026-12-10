import { View } from "nsh";
import { BloodPressureLog } from "ely/medical";
import { sample } from "../samples/medical";

/** 0915 BloodPressureLog: blood pressure readings: systolic and diastolic over time as lines, a new reading entered and added, and each reading in a table with its class from normal to stage 2. */
export function Demo() {
  return (
    <View class="gap-6">
      <BloodPressureLog times={sample.bp_times} systolic={sample.bp_systolic} diastolic={sample.bp_diastolic} />
      <BloodPressureLog times={sample.bp_times} systolic={sample.bp_systolic} diastolic={sample.bp_diastolic} variant="striped" />
    </View>
  );
}
