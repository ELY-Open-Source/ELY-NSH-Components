import { View } from "nsh";
import { LabResultCard } from "ely/medical";
import { sample } from "../samples/medical";

/** 0822 LabResultCard: one lab result: the value and unit large, flagged low, in range or high against the reference range shown beside it, and the last results as a trend. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabResultCard test={sample.lab_tests[0]} value={4.2} unit="mmol/L" low={0} high={3} trend={sample.ldl_trend} />
      <LabResultCard test={sample.lab_tests[1]} value={5.4} unit="mmol/L" low={4} high={6} trend={sample.glucose_results} variant="bars" />
    </View>
  );
}
