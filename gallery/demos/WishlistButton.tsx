import { View } from "nsh";
import { WishlistButton } from "ely/commerce";

/** 0607 WishlistButton: a save key that latches when the product is on the wishlist, counts the saves beside it and offers an undo in a toast. */
export function Demo() {
  return (
    <View class="gap-6">
      <WishlistButton count={128} />
      <WishlistButton saved={true} count={128} variant="accent" size="large" />
    </View>
  );
}
