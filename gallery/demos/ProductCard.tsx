import { View } from "nsh";
import { ProductCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0589 ProductCard: a product as a card: its photo square, the name, the price with the old price struck beside it, the stars, and an add key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductCard title={sample.products[0]} src={sample.photos[0]} price={sample.prices[0]} was={sample.was[0]} stars={4} />
      <ProductCard title={sample.products[1]} src={sample.photos[1]} price={sample.prices[1]} stars={5} variant="rail" />
    </View>
  );
}
