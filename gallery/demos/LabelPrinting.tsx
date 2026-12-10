import { View } from "nsh";
import { LabelPrinting } from "ely/industry";

/** 2235 LabelPrinting: a label to print: the product and lot, the code as a barcode, how many copies, and a key to print them. */
export function Demo() {
  return (
    <View class="gap-6">
      <LabelPrinting product="Bracket B-12" lot="L-0420" code="0420123456789" />
      <LabelPrinting product="Housing H-4" lot="L-0421" code="0421998877665" variant="plate" />
    </View>
  );
}
