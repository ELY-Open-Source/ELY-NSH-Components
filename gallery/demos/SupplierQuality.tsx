import { View } from "nsh";
import { SupplierQuality } from "ely/industry";
import { sample } from "../samples/industry";

/** 2253 SupplierQuality: suppliers compared: each supplier's quality, delivery, cost and response on a radar, and the defect rate for each in parts per million. */
export function Demo() {
  return (
    <View class="gap-6">
      <SupplierQuality suppliers={sample.suppliers} scores={[[92, 85, 70, 88], [78, 94, 82, 71], [85, 72, 90, 80]]} ppm={sample.supplier_ppm} />
      <SupplierQuality suppliers={sample.suppliers} scores={[[88, 90, 74, 82], [80, 86, 88, 77], [70, 78, 92, 84]]} ppm={sample.supplier_ppm} variant="outline" />
    </View>
  );
}
