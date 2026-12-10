import { View } from "nsh";
import { StockScreener } from "ely/finance";
import { sample } from "../samples/finance";

/** 0430 StockScreener: stocks filtered by rules built from fields, comparisons and values, the matches below as they change. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockScreener results={sample.screener} />
      <StockScreener results={sample.screener} variant="outline" size="small" />
    </View>
  );
}
