import { View } from "nsh";
import { MerchantLogoRow } from "ely/banking";
import { sample } from "../samples/banking";

/** 0531 MerchantLogoRow: the merchants paid most, each mark over its name in a row that wraps; one opens its spending. */
export function Demo() {
  return (
    <View class="gap-6">
      <MerchantLogoRow names={sample.merchants} />
      <MerchantLogoRow names={sample.merchants} variant="round" size="large" />
    </View>
  );
}
