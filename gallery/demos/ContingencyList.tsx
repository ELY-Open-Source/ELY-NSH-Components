import { View } from "nsh";
import { ContingencyList } from "ely/energy";
import { sample } from "../samples/energy";

/** 2311 ContingencyList: the N-1 study: each outage with the element it loads most and how far, all of them or only violations, each to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContingencyList outages={sample.contingencies} elements={sample.contingency_elements} loading={[96, 112, 88, 104, 71]} />
      <ContingencyList outages={sample.contingencies} elements={sample.contingency_elements} loading={[96, 112, 88, 104, 71]} variant="ledger" />
    </View>
  );
}
