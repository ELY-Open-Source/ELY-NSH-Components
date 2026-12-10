import { View } from "nsh";
import { ProductTitlePrice } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0592 ProductTitlePrice: the top of a product page: brand, name, stars with the review count as a link, the price large and a cut badge when it is marked down. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductTitlePrice brand={sample.brand} title={sample.products[0]} price={39} was={52} currency="USD" stars={4} reviews={182} />
      <ProductTitlePrice brand={sample.brand} title={sample.products[1]} price={320} currency="USD" stars={5} reviews={41} variant="display" />
    </View>
  );
}
