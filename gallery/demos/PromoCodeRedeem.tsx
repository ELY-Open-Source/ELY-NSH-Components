import { View } from "nsh";
import { PromoCodeRedeem } from "ely/saas";

/** 1115 PromoCodeRedeem: redeeming a promo code: the code typed and applied, why it failed if it did, and the code in force as a tag that can be removed. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromoCodeRedeem applied="" error="" loading={false} />
      <PromoCodeRedeem applied="WINTER20" error="" loading={false} variant="ink" />
    </View>
  );
}
