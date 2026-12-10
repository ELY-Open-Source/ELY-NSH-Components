import { View } from "nsh";
import { DowntimePareto } from "ely/industry";
import { sample } from "../samples/industry";

/** 2207 DowntimePareto: where the downtime went: minutes lost per reason as bars, largest first, with the total, the count of stops and the top reason. */
export function Demo() {
  return (
    <View class="gap-6">
      <DowntimePareto reasons={sample.downtime_reasons} minutes={[142, 96, 61, 38, 22, 9]} stops={27} />
      <DowntimePareto reasons={sample.downtime_reasons} minutes={[88, 64, 40, 31, 12, 6]} stops={19} variant="histogram" />
    </View>
  );
}
