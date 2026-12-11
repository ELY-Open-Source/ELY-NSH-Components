import { View } from "nsh";
import { GraderConfig } from "ely/ai";
import { sample } from "../samples/ai";

/** 2591 GraderConfig: how answers are graded: the grader kind, the rubric a judge follows, the score to pass, and a key to save it. */
export function Demo() {
  return (
    <View class="gap-6">
      <GraderConfig rubric={sample.grader_rubric} kind={2} pass={0.7} />
      <GraderConfig kind={0} pass={1} variant="card" />
    </View>
  );
}
