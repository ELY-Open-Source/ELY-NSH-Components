import { View } from "nsh";
import { MtbfMttrCard } from "ely/industry";
import { sample } from "../samples/industry";

/** 2219 MtbfMttrCard: reliability in two cards: mean time between failures and mean time to repair, each with its change and trend over the period. */
export function Demo() {
  return (
    <View class="gap-6">
      <MtbfMttrCard mtbf={412} mttr={3.4} mtbfTrend={[352, 371, 380, 396, 412]} mttrTrend={[4.6, 4.1, 3.9, 3.6, 3.4]} period={sample.period} />
      <MtbfMttrCard mtbf={188} mttr={6.2} mtbfTrend={[240, 221, 205, 196, 188]} mttrTrend={[5.1, 5.4, 5.8, 6.0, 6.2]} period={sample.period} variant="ink" />
    </View>
  );
}
