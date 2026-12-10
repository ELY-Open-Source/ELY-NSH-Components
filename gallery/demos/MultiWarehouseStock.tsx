import { View } from "nsh";
import { MultiWarehouseStock } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0754 MultiWarehouseStock: one SKU list across every warehouse as a cross table with totals; a cell picked names its SKU and warehouse below. */
export function Demo() {
  return (
    <View class="gap-6">
      <MultiWarehouseStock skus={sample.skus} warehouses={sample.warehouses} units={sample.warehouse_units} />
      <MultiWarehouseStock skus={sample.skus} warehouses={sample.warehouses} units={sample.warehouse_units} variant="plain" />
    </View>
  );
}
