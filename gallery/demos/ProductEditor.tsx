import { View } from "nsh";
import { ProductEditor } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0687 ProductEditor: editing a product in sections: the name and description, the photo uploaded into a frame, the price, and its tags; saved as one. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductEditor title={sample.products[0]} description={sample.description} price={49} currency="USD" tags={sample.product_tags} />
      <ProductEditor title={sample.products[1]} description={sample.description} price={320} currency="USD" tags={sample.product_tags} variant="card" />
    </View>
  );
}
