import { View } from "nsh";
import { SkuDetail } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0742 SkuDetail: one SKU on a page: its photo and attributes, on hand, allocated and available as readings, and the last thirty days of stock as a trace. */
export function Demo() {
  return (
    <View class="gap-6">
      <SkuDetail name={sample.products[0]} sku={sample.skus[0]} photo={sample.photos[0]} details={sample.sku_details} values={sample.sku_values} trend={sample.stock_trend} />
      <SkuDetail name={sample.products[1]} sku={sample.skus[1]} photo={sample.photos[1]} details={sample.sku_details} values={sample.sku_values} trend={sample.stock_trend} variant="bars" />
    </View>
  );
}
