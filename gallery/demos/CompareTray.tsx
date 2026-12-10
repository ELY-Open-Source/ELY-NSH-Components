import { View } from "nsh";
import { CompareTray } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0626 CompareTray: the products picked to compare, docked as removable tags with a compare key that wakes at two and opens them side by side. */
export function Demo() {
  return (
    <View class="gap-6">
      <CompareTray products={sample.compare} features={sample.compare_features} values={sample.compare_values} />
      <CompareTray products={sample.compare} features={sample.compare_features} values={sample.compare_values} variant="columns" />
    </View>
  );
}
