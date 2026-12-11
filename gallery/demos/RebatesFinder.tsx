import { View } from "nsh";
import { RebatesFinder } from "ely/energy";
import { sample } from "../samples/energy";

/** 2386 RebatesFinder: rebates and incentives: kinds to filter by, and each rebate with its amount as a tile to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <RebatesFinder rebates={sample.rebates} amounts={sample.rebate_amounts} kinds={[0, 1, 2, 0, 3]} />
      <RebatesFinder rebates={sample.rebates} amounts={sample.rebate_amounts} kinds={[0, 1, 2, 0, 3]} variant="accent" />
    </View>
  );
}
