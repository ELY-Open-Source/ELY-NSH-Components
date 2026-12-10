import { View } from "nsh";
import { ProductDescription } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0598 ProductDescription: the long description clipped to a few lines that open in place, with the product's highlights as a numbered list under it. */
export function Demo() {
  return (
    <View class="gap-6">
      <ProductDescription text={sample.description} highlights={sample.highlights} lines={3} />
      <ProductDescription text={sample.description} highlights={sample.highlights} lines={2} variant="index" />
    </View>
  );
}
