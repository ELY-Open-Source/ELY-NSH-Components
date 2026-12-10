import { View } from "nsh";
import { GiftCardPurchase } from "ely/commerce";

/** 0676 GiftCardPurchase: buying a gift card: the amount picked from presets or typed, who it is for, a note and the send date, the card drawn with the amount as you go. */
export function Demo() {
  return (
    <View class="gap-6">
      <GiftCardPurchase amounts={[25, 50, 100, 200]} currency="USD" />
      <GiftCardPurchase amounts={[25, 50, 100, 200]} currency="USD" variant="bare" />
    </View>
  );
}
