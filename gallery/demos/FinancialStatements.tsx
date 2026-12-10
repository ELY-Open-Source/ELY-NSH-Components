import { View } from "nsh";
import { FinancialStatements } from "ely/finance";
import { sample } from "../samples/finance";

/** 0419 FinancialStatements: income, balance sheet and cash flow by period: statement on folder tabs, annual or quarterly on a switch, line items in a ledger. */
export function Demo() {
  return (
    <View class="gap-6">
      <FinancialStatements periods={sample.periods} statements={sample.statements} />
      <FinancialStatements periods={sample.periods} statements={sample.statements} value={1} variant="striped" />
    </View>
  );
}
