import { View } from "nsh";
import { EvalSuiteList } from "ely/ai";
import { sample } from "../samples/ai";

/** 2588 EvalSuiteList: the eval suites: each suite with its cases, its scores over recent runs as a trace, and a key to run it. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvalSuiteList suites={sample.eval_suites} cases={sample.eval_cases} trends={[[0.71, 0.74, 0.78, 0.81], [0.9, 0.88, 0.91, 0.92], [0.55, 0.6, 0.58, 0.66]]} />
      <EvalSuiteList suites={sample.eval_suites} cases={sample.eval_cases} trends={[[0.71, 0.74, 0.78, 0.81], [0.9, 0.88, 0.91, 0.92], [0.55, 0.6, 0.58, 0.66]]} variant="bars" />
    </View>
  );
}
