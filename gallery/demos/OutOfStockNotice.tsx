import { View } from "nsh";
import { OutOfStockNotice } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0642 OutOfStockNotice: a product that has run out: a warning, an email box to be told when it is back, a thanks once asked, and a link to similar products. */
export function Demo() {
  return (
    <View class="gap-6">
      <OutOfStockNotice product={sample.products[1]} email={sample.email} />
      <OutOfStockNotice product={sample.products[1]} variant="danger" />
    </View>
  );
}
