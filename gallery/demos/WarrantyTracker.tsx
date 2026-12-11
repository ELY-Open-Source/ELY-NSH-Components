import { View } from "nsh";
import { WarrantyTracker } from "ely/energy";
import { sample } from "../samples/energy";

/** 2352 WarrantyTracker: the battery warranty: its terms, and how much of the warranted years, cycles and throughput are used, each on a bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <WarrantyTracker terms={sample.warranty_terms} used={[28, 24, 31]} />
      <WarrantyTracker terms={sample.warranty_terms} used={[74, 88, 69]} variant="cells" />
    </View>
  );
}
