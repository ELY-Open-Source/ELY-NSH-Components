import { View } from "nsh";
import { RefundSummary } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0654 RefundSummary: what comes back for a return: the items, shipping and any restocking fee as rows, the refund large, where it lands and how far along it is. */
export function Demo() {
  return (
    <View class="gap-6">
      <RefundSummary amounts={[344, 0, 12]} stage={1} method={sample.payment[0]} currency="USD" />
      <RefundSummary amounts={[344, 0, 12]} stage={2} method={sample.payment[0]} currency="USD" variant="cells" />
    </View>
  );
}
