import { View } from "nsh";
import { CaseLifecycle } from "ely/gov";
import { sample } from "../samples/gov";

/** 2438 CaseLifecycle: a case's closed loop: the six stages from report to closing with when each was reached, and a ring of how far the case has come. */
export function Demo() {
  return (
    <View class="gap-6">
      <CaseLifecycle case={sample.case_title} times={sample.loop_times} current={3} />
      <CaseLifecycle case={sample.case_title} times={sample.loop_times} current={3} variant="row" />
    </View>
  );
}
