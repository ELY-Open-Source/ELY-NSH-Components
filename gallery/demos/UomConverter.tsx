import { View } from "nsh";
import { UomConverter } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0757 UomConverter: a quantity turned from one unit of measure to another, each unit's size in base units listed below. */
export function Demo() {
  return (
    <View class="gap-6">
      <UomConverter units={sample.uoms} sizes={[1, 12, 144, 1728]} />
      <UomConverter units={sample.uoms} sizes={[1, 12, 144, 1728]} variant="quiet" />
    </View>
  );
}
