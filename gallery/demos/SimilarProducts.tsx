import { View } from "nsh";
import { SimilarProducts } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0604 SimilarProducts: products like this one as a grid of cards with their prices, and a link to see the whole range. */
export function Demo() {
  return (
    <View class="gap-6">
      <SimilarProducts titles={sample.products} prices={sample.prices} />
      <SimilarProducts titles={sample.products} prices={sample.prices} variant="masonry" />
    </View>
  );
}
