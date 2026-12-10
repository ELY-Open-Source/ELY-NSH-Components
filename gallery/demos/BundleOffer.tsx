import { View } from "nsh";
import { BundleOffer } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0602 BundleOffer: a product sold with its add-ons: each ticked in or out, the bundle price and the saving worked out as the ticks change, added in one go. */
export function Demo() {
  return (
    <View class="gap-6">
      <BundleOffer items={sample.bundle} prices={[89, 24, 12]} discount={0.15} currency="USD" />
      <BundleOffer items={sample.bundle} prices={[89, 24, 12]} discount={0.15} currency="USD" variant="card" />
    </View>
  );
}
