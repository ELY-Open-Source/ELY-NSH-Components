import { View } from "nsh";
import { TipSelector } from "ely/banking";

/** 0547 TipSelector: a tip as a share of the bill or an amount typed in; the tip and the new total read out together. */
export function Demo() {
  return (
    <View class="gap-6">
      <TipSelector bill={64.8} shares={[15, 18, 20, 25]} currency="USD" />
      <TipSelector bill={64.8} shares={[10, 15, 20]} currency="EUR" variant="solid" size="large" />
    </View>
  );
}
