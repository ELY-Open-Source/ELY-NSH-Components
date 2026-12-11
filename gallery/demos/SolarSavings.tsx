import { View } from "nsh";
import { SolarSavings } from "ely/energy";
import { sample } from "../samples/energy";

/** 2379 SolarSavings: what the panels save: savings this month, over their life and in carbon, the solar used at home against exported, and savings month by month. */
export function Demo() {
  return (
    <View class="gap-6">
      <SolarSavings savings={sample.solar_savings} uses={[312, 188]} months={sample.months} monthly={[42, 58, 77, 91, 103, 84]} />
      <SolarSavings savings={sample.solar_savings} uses={[312, 188]} months={sample.months} monthly={[42, 58, 77, 91, 103, 84]} variant="pie" />
    </View>
  );
}
