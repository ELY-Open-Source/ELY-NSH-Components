import { View } from "nsh";
import { PackageDimensionsInput } from "ely/logistics";

/** 0718 PackageDimensionsInput: a parcel's length, width, height and weight in fields that share a unit, with the dimensional weight worked out beside them. */
export function Demo() {
  return (
    <View class="gap-6">
      <PackageDimensionsInput value={[40, 30, 20, 5]} />
      <PackageDimensionsInput value={[60, 40, 40, 12]} variant="stepper" size="small" />
    </View>
  );
}
