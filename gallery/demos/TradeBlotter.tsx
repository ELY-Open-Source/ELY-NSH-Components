import { View } from "nsh";
import { TradeBlotter } from "ely/finance";
import { sample } from "../samples/finance";

/** 0389 TradeBlotter: the day's executions in a ledger with removable filters, the count, volume and notional totalled above. */
export function Demo() {
  return (
    <View class="gap-6">
      <TradeBlotter trades={sample.trades} filters={sample.blotter_filters} totals={sample.blotter_totals} />
      <TradeBlotter trades={sample.trades} totals={sample.blotter_totals} variant="striped" size="small" />
    </View>
  );
}
