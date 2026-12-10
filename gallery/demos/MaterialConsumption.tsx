import { View } from "nsh";
import { MaterialConsumption } from "ely/industry";
import { sample } from "../samples/industry";

/** 2232 MaterialConsumption: material used against the plan: planned and used per material as paired bars, and each material's planned, used and variance in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <MaterialConsumption materials={sample.materials} planned={[12, 4.5, 820, 36]} used={[12.6, 4.4, 851, 35.1]} unit="t" />
      <MaterialConsumption materials={sample.materials} planned={[10, 4, 760, 30]} used={[9.7, 4.3, 790, 31.2]} unit="t" variant="stacked" />
    </View>
  );
}
