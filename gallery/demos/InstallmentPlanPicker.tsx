import { View } from "nsh";
import { InstallmentPlanPicker } from "ely/banking";

/** 0526 InstallmentPlanPicker: a purchase turned into instalments: each plan's monthly payment, fee and total side by side, the cheapest marked, one picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <InstallmentPlanPicker amount={1499} months={[3, 6, 12]} fees={[0, 0.35, 0.6]} currency="USD" />
      <InstallmentPlanPicker amount={1499} months={[3, 6, 12]} fees={[0, 0.35, 0.6]} currency="USD" variant="columns" />
    </View>
  );
}
