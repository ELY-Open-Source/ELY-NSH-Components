import { View } from "nsh";
import { ChargeCostSummary } from "ely/car";

/** 1700 ChargeCostSummary: what charging cost this period: the total against last period, and the share at home, public and fast chargers. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargeCostSummary total="£84" delta="-12%" costs={[30, 20, 34]} />
      <ChargeCostSummary total="£112" delta="+9%" costs={[22, 40, 50]} variant="donut" />
    </View>
  );
}
