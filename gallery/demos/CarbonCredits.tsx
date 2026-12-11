import { View } from "nsh";
import { CarbonCredits } from "ely/energy";
import { sample } from "../samples/energy";

/** 2365 CarbonCredits: carbon allowances: allowances held and their change, held, surrendered and short each year, and a key to buy the shortfall. */
export function Demo() {
  return (
    <View class="gap-6">
      <CarbonCredits held="412,000" delta="+8%" years={sample.years} volumes={sample.allowances} />
      <CarbonCredits held="96,500" delta="-21%" years={sample.years} volumes={sample.allowances} variant="ink" />
    </View>
  );
}
