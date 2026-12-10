import { View } from "nsh";
import { StockLevelTable } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0741 StockLevelTable: stock on hand per SKU as a table narrowed to all, low or out on a strip and by a search; a row opens the SKU. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockLevelTable rows={sample.stock_rows} levels={[0, 1, 0, 2, 1, 0]} />
      <StockLevelTable rows={sample.stock_rows} levels={[0, 1, 0, 2, 1, 0]} variant="striped" />
    </View>
  );
}
