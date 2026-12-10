import { View } from "nsh";
import { VariantSelector } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0593 VariantSelector: a product's colour as swatches and its size as chips, sold-out sizes greyed and unpressable, the pick spelled out under them. */
export function Demo() {
  return (
    <View class="gap-6">
      <VariantSelector colors={sample.colors} sizes={sample.sizes} soldout={["XS"]} />
      <VariantSelector colors={sample.colors} sizes={sample.sizes} soldout={["XL", "XS"]} variant="strip" size="large" />
    </View>
  );
}
