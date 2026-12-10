import { View } from "nsh";
import { WishlistGame } from "ely/game";
import { sample } from "../samples/game";

/** 2160 WishlistGame: the wishlist: each wished item with its price and a tag when on sale, a switch to hear about sales, and keys to buy or remove. */
export function Demo() {
  return (
    <View class="gap-6">
      <WishlistGame items={sample.store_items} prices={sample.store_prices} sale={[1, 3]} alerts />
      <WishlistGame items={sample.store_items.slice(0, 2)} prices={sample.store_prices} variant="dot" />
    </View>
  );
}
