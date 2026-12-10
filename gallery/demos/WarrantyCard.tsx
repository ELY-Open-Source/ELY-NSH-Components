import { View } from "nsh";
import { WarrantyCard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0660 WarrantyCard: a product's warranty: its serial in a window, a ring of how much of the cover has run, when it ends, and a key to make a claim. */
export function Demo() {
  return (
    <View class="gap-6">
      <WarrantyCard product={sample.products[1]} serial={sample.serial} used={0.35} ends={sample.warranty_end} />
      <WarrantyCard product={sample.products[1]} serial={sample.serial} used={0.8} ends={sample.warranty_end} variant="segments" />
    </View>
  );
}
