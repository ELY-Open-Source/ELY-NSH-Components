import { View } from "nsh";
import { ProductGrid } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0590 ProductGrid: products as photo tiles with name and price that fold to as many columns as the width holds; a tile opens its product. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductGrid titles={sample.products} photos={sample.photos} prices={sample.prices} />
      <ProductGrid titles={sample.products} photos={sample.photos} prices={sample.prices} variant="bleed" />
    </View>
  );
}
