import { View } from "nsh";
import { PositionsTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0400 PositionsTable: open positions with cost, market value and unrealised P&L, a segmented switch between all, long and short. */
export function Demo() {
  return (
    <View class="gap-6">
      <PositionsTable positions={sample.positions} />
      <PositionsTable positions={sample.positions} value={1} variant="striped" size="small" />
    </View>
  );
}
