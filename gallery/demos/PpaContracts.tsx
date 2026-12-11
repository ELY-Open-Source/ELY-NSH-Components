import { View } from "nsh";
import { PpaContracts } from "ely/energy";
import { sample } from "../samples/energy";

/** 2363 PpaContracts: power purchase agreements: a view by status with counts, and each contract with its counterparty, volume, price and term, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <PpaContracts counts={["6", "2", "3"]} contracts={sample.ppas} terms={sample.ppa_terms} />
      <PpaContracts counts={["6", "2", "3"]} view={1} contracts={sample.ppas} terms={sample.ppa_terms} variant="index" />
    </View>
  );
}
