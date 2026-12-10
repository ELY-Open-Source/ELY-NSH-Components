import { View } from "nsh";
import { TradeSurveillanceList } from "ely/finance";
import { sample } from "../samples/finance";

/** 0446 TradeSurveillanceList: trades flagged by surveillance rules, the rules filtered on chips and the open alerts counted on a badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <TradeSurveillanceList alerts={sample.surveillance} open={4} />
      <TradeSurveillanceList alerts={sample.surveillance} open={4} variant="ledger" size="small" />
    </View>
  );
}
