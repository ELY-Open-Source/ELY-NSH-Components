import { View } from "nsh";
import { DefectPareto } from "ely/industry";
import { sample } from "../samples/industry";

/** 2244 DefectPareto: which defects matter most: defect counts as tiles sized by share, and each defect's count, share and running share in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <DefectPareto defects={sample.defects} counts={[124, 81, 47, 30, 18, 9]} />
      <DefectPareto defects={sample.defects} counts={[96, 74, 52, 21, 12, 6]} variant="outline" />
    </View>
  );
}
