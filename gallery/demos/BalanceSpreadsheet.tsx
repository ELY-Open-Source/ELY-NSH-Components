import { View } from "nsh";
import { BalanceSpreadsheet } from "ely/game";
import { sample } from "../samples/game";

/** 2176 BalanceSpreadsheet: tuning the numbers: a sheet of levels and their values with live formulas, and the curve of the chosen column drawn beside it. */
export function Demo() {
  return (
    <View class="gap-6">
      <BalanceSpreadsheet columns={sample.balance_columns} rows={sample.balance_rows} curve={[100, 240, 420, 680, 1020, 1460]} />
      <BalanceSpreadsheet columns={sample.balance_columns} rows={sample.balance_rows} curve={[10, 14, 19, 25, 32, 40]} variant="ledger" />
    </View>
  );
}
