import { View } from "nsh";
import { PromoBanner } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0668 PromoBanner: a promotion across the top: its message and key, the time left counted inline, closed for the visit with a cross. */
export function Demo() {
  return (
    <View class="gap-6">
      <PromoBanner message={sample.promo} action={sample.promo_action} ends={Date.now() + 26 * 3600e3} />
      <PromoBanner message={sample.promo} action={sample.promo_action} ends={Date.now() + 26 * 3600e3} variant="warning" />
    </View>
  );
}
