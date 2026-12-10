import { View } from "nsh";
import { StockMovementLog } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0755 StockMovementLog: every movement of stock in time order: receipts, picks and adjustments counted as readings above, who did what below, filtered by kind, with earlier entries loaded on request. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockMovementLog actors={sample.movement_actors} actions={sample.movement_actions} kinds={sample.movement_kinds} times={sample.movement_times} />
      <StockMovementLog actors={sample.movement_actors} actions={sample.movement_actions} kinds={sample.movement_kinds} times={sample.movement_times} variant="lines" />
    </View>
  );
}
