import { View } from "nsh";
import { VariantMatrixEditor } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0688 VariantMatrixEditor: every colour and size pair of a product as rows of an editable sheet, its SKU, price and stock typed in place. */
export function Demo() {
  return (
    <View class="gap-6">
      <VariantMatrixEditor colors={sample.colors} sizes={sample.sizes} cells={sample.matrix} />
      <VariantMatrixEditor colors={sample.colors} sizes={sample.sizes} cells={sample.matrix} variant="sheet" />
    </View>
  );
}
