import { View } from "nsh";
import { CounterpartyRiskCard } from "ely/finance";
import { sample } from "../samples/finance";

/** 0452 CounterpartyRiskCard: a counterparty: its credit on a gauge, exposure against limit and collateral listed, its CDS spread over a month. */
export function Demo() {
  return (
    <View class="gap-6">
      <CounterpartyRiskCard name={sample.counterparty} score={72} terms={sample.counterparty_terms} spread={[61, 63, 60, 66, 71, 69, 74]} />
      <CounterpartyRiskCard name={sample.counterparty} score={41} terms={sample.counterparty_terms} spread={[88, 94, 101, 97, 112, 120]} variant="ink" />
    </View>
  );
}
