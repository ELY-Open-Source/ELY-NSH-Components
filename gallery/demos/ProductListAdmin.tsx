import { View } from "nsh";
import { ProductListAdmin } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0686 ProductListAdmin: the catalogue for the shop: a toolbar to add or export, a search over names, and the products as a table of name, price, stock and status that opens a row. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductListAdmin rows={sample.catalogue} />
      <ProductListAdmin rows={sample.catalogue} variant="striped" size="small" />
    </View>
  );
}
