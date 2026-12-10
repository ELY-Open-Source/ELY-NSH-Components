import { View } from "nsh";
import { CreditCardStatement } from "ely/banking";
import { sample } from "../samples/banking";

/** 0524 CreditCardStatement: a credit card statement: balance, minimum due, due date and limit in a strip, the period's charges in a table, paid with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreditCardStatement figures={sample.statement_figures} rows={sample.statement_rows} />
      <CreditCardStatement figures={sample.statement_figures} rows={sample.statement_rows} variant="ledger" size="small" />
    </View>
  );
}
