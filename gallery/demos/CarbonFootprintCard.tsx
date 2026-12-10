import { View } from "nsh";
import { CarbonFootprintCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0810 CarbonFootprintCard: the emissions from shipping: the total in tonnes of CO2e, the share by mode as a donut, per shipment with its trend, and how it was worked out. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarbonFootprintCard total={412.6} modes={[300, 40, 60, 12.6]} perShipment="8.4 KG" change="-2.0%" method={sample.carbon_method} />
      <CarbonFootprintCard total={412.6} modes={[300, 40, 60, 12.6]} perShipment="8.4 KG" change="+0.6%" method={sample.carbon_method} variant="pie" />
    </View>
  );
}
