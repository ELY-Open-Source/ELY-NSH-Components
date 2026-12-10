import { View } from "nsh";
import { HazmatDeclaration } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0719 HazmatDeclaration: declaring dangerous goods: a switch says the parcel holds some, then the class, the UN number, the quantity and the packing checks appear; declared once all are ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <HazmatDeclaration value={sample.un_number} />
      <HazmatDeclaration value={sample.un_number} variant="card" />
    </View>
  );
}
