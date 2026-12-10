import { View } from "nsh";
import { QuestionMath } from "ely/education";
import { sample } from "../samples/education";

/** 0977 QuestionMath: a worked maths answer: the problem, a formula field with the usual functions, the value it works out to, and a key that checks it against the answer within a tolerance. */
export function Demo() {
  return (
    <View class="gap-6">
      <QuestionMath progress={sample.q_progress[6]} problem={sample.math_problem} answer={78.54} unit="cm²" />
      <QuestionMath progress={sample.q_progress[7]} problem={sample.math_problem} answer={78.54} unit="cm²" variant="inline" />
    </View>
  );
}
