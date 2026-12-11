import { View } from "nsh";
import { SettlementStatement } from "ely/energy";
import { sample } from "../samples/energy";

/** 2361 SettlementStatement: a settlement statement: the period, market and invoice, each charge line, the amount due, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SettlementStatement header={sample.settlement_header} lines={sample.settlement_lines} due={128440.17} />
      <SettlementStatement header={sample.settlement_header} lines={sample.settlement_lines} due={-3120.5} variant="bare" />
    </View>
  );
}
