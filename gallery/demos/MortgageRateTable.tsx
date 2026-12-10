import { View } from "nsh";
import { MortgageRateTable } from "ely/banking";
import { sample } from "../samples/banking";

/** 0560 MortgageRateTable: mortgage rates by product: fixed or adjustable picked, rows sorted by rate, APR, points or term. */
export function Demo() {
  return (
    <View class="gap-6">
      <MortgageRateTable rows={sample.mortgage_rates} />
      <MortgageRateTable rows={sample.mortgage_rates} variant="ledger" />
    </View>
  );
}
