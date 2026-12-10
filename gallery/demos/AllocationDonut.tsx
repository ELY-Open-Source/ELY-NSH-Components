import { View } from "nsh";
import { AllocationDonut } from "ely/finance";
import { sample } from "../samples/finance";

/** 0401 AllocationDonut: holdings by weight as a donut, the total in the middle and a legend that hides slices. */
export function Demo() {
  return (
    <View class="gap-6">
      <AllocationDonut slices={sample.classes} values={[48, 22, 14, 9, 7]} total={sample.portfolio_value} />
      <AllocationDonut slices={sample.classes} values={[48, 22, 14, 9, 7]} total={sample.portfolio_value} variant="pie" />
    </View>
  );
}
