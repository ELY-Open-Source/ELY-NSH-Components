import { View } from "nsh";
import { ReturnRequestWizard } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0651 ReturnRequestWizard: returning items in four steps: tick the items, give the reason, pick how they go back, check it over and send. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReturnRequestWizard items={sample.products} />
      <ReturnRequestWizard items={sample.products} variant="numbered" />
    </View>
  );
}
