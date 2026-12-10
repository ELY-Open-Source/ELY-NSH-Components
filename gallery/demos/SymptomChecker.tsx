import { View } from "nsh";
import { SymptomChecker } from "ely/medical";
import { sample } from "../samples/medical";

/** 0831 SymptomChecker: a symptom check in steps: the symptoms picked as chips, how long they have lasted, how bad they are, then advice on where to seek care that rises with severity. */
export function Demo() {
  return (
    <View class="gap-6">
      <SymptomChecker symptoms={sample.symptoms} />
      <SymptomChecker symptoms={sample.symptoms} variant="numbered" />
    </View>
  );
}
