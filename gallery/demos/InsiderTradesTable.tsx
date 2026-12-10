import { View } from "nsh";
import { InsiderTradesTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0428 InsiderTradesTable: insider buys and sells with role, shares and value, the net over six months on a sparkline and in a strip. */
export function Demo() {
  return (
    <View class="gap-6">
      <InsiderTradesTable trades={sample.insiders} net={[-12, -4, 3, -20, 8, -2]} totals={sample.insider_totals} />
      <InsiderTradesTable trades={sample.insiders} net={[-12, -4, 3, -20, 8, -2]} totals={sample.insider_totals} variant="striped" size="small" />
    </View>
  );
}
