import { View } from "nsh";
import { EligibilityChecker } from "ely/gov";
import { sample } from "../samples/gov";

/** 2417 EligibilityChecker: a quick self-check: yes-or-no questions one at a time, then whether the person qualifies and a key to start over. */
export function Demo() {
  return (
    <View class="gap-6">
      <EligibilityChecker questions={sample.eligibility_questions} needed={[0, 0, 1]} />
      <EligibilityChecker questions={sample.eligibility_questions} needed={[0, 0, 1]} variant="inset" />
    </View>
  );
}
