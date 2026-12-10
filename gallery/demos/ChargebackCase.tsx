import { View } from "nsh";
import { ChargebackCase } from "ely/banking";
import { sample } from "../samples/banking";

/** 0543 ChargebackCase: a chargeback against a merchant: its status and a countdown to the reply deadline, what happened on a ledger, the evidence filed, a reply sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargebackCase status={sample.case_status} deadline={Date.now() + 604800000} events={sample.case_events} times={sample.case_times} files={sample.case_files} />
      <ChargebackCase status={sample.case_status} deadline={Date.now() + 604800000} events={sample.case_events} times={sample.case_times} files={sample.case_files} variant="rail" />
    </View>
  );
}
