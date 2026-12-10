import { View } from "nsh";
import { LoanStatusTimeline } from "ely/banking";
import { sample } from "../samples/banking";

/** 0561 LoanStatusTimeline: a loan application's progress: its stage stamped, each stage dated on a rail, the loan officer's card to message or call. */
export function Demo() {
  return (
    <View class="gap-6">
      <LoanStatusTimeline value={2} times={sample.loan_times} officer={sample.officer} />
      <LoanStatusTimeline value={4} times={sample.loan_times} officer={sample.officer} variant="ledger" />
    </View>
  );
}
