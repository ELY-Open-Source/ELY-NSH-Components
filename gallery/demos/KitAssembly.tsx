import { View } from "nsh";
import { KitAssembly } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0756 KitAssembly: building kits from parts: each part with how many a kit needs and how many are on hand, the most kits the parts allow, and how many to build. */
export function Demo() {
  return (
    <View class="gap-6">
      <KitAssembly kit={sample.kit} parts={sample.kit_parts} need={[1, 2, 4]} have={[18, 30, 52]} />
      <KitAssembly kit={sample.kit} parts={sample.kit_parts} need={[1, 2, 4]} have={[18, 30, 52]} variant="stepper" />
    </View>
  );
}
