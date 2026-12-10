import { View } from "nsh";
import { MaintenanceWorkOrder } from "ely/industry";

/** 2208 MaintenanceWorkOrder: a work order to raise: the asset and number, a title, the priority, what is wrong, and the date it is due. */
export function Demo() {
  return (
    <View class="gap-6">
      <MaintenanceWorkOrder asset="P-101A Feed pump" number="WO-5521" />
      <MaintenanceWorkOrder asset="CV-2 Packing" number="WO-5522" variant="bare" />
    </View>
  );
}
