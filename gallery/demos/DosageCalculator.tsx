import { View } from "nsh";
import { DosageCalculator } from "ely/medical";
import { sample } from "../samples/medical";

/** 0901 DosageCalculator: a weight-based dose: weight, dose per kilogram and the concentration in, the dose in milligrams and the volume in millilitres out, a warning above the maximum, and a key to use it. */
export function Demo() {
  return (
    <View class="gap-6">
      <DosageCalculator drug={sample.calc_drug} max={1000} />
      <DosageCalculator drug={sample.calc_drug} max={250} variant="spin" />
    </View>
  );
}
