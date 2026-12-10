import { View } from "nsh";
import { StocktakeReport } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0759 StocktakeReport: the result of a full count: counted, variance and value adrift as readings, accuracy on a ring, the biggest variances in a table, and approval held to post. */
export function Demo() {
  return (
    <View class="gap-6">
      <StocktakeReport values={sample.stocktake_values} accuracy={98.2} rows={sample.stocktake_rows} />
      <StocktakeReport values={sample.stocktake_values} accuracy={98.2} rows={sample.stocktake_rows} variant="segments" />
    </View>
  );
}
