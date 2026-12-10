import { View } from "nsh";
import { BomViewer } from "ely/industry";
import { sample } from "../samples/industry";

/** 2231 BomViewer: a bill of materials: the product and its revision, the parts nested by assembly with quantity and unit, and how many lines it holds. */
export function Demo() {
  return (
    <View class="gap-6">
      <BomViewer product="Pump PX-40" revision="Rev C" rows={sample.bom} depths={[0, 1, 1, 2, 2, 1, 0, 1]} />
      <BomViewer product="Pump PX-40" revision="Rev D" rows={sample.bom} depths={[0, 1, 1, 2, 2, 1, 0, 1]} variant="outline" />
    </View>
  );
}
