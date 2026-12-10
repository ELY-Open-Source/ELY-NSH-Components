import { View } from "nsh";
import { PromoApply } from "ely/travel";
import { sample } from "../samples/travel";

/** 1746 PromoApply: a promo code: a field to type it, a key to apply it, and the saving or the reason it failed. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromoApply code={sample.promo_code} saving={sample.promo_saving} />
      <PromoApply code={sample.promo_code} invalid variant="code" />
    </View>
  );
}
