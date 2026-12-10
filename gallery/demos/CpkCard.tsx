import { View } from "nsh";
import { CpkCard } from "ely/industry";
import { sample } from "../samples/industry";

/** 2243 CpkCard: process capability for one characteristic: Cpk and Ppk on segments, whether it is capable, and the limits, mean and spread behind them. */
export function Demo() {
  return (
    <View class="gap-6">
      <CpkCard name="Bore Ø 25 mm" cpk={1.67} ppk={1.52} figures={sample.cpk_figures} />
      <CpkCard name="Flange flatness" cpk={1.08} ppk={0.97} figures={sample.cpk_figures} variant="lcd" />
    </View>
  );
}
