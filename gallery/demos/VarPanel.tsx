import { View } from "nsh";
import { VarPanel } from "ely/finance";
import { sample } from "../samples/finance";

/** 0438 VarPanel: value at risk at a chosen confidence and horizon read off the P&L distribution, the cut drawn as the histogram's tail. */
export function Demo() {
  return (
    <View class="gap-6">
      <VarPanel pnl={Array.from({ length: 500 }, (_, i) => Math.round(Math.sin(i * 12.9898) * 43758.5453 % 1 * 80000))} bins={sample.var_bins} />
      <VarPanel pnl={Array.from({ length: 500 }, (_, i) => Math.round(Math.sin(i * 78.233) * 43758.5453 % 1 * 120000))} bins={sample.var_bins} variant="ink" />
    </View>
  );
}
