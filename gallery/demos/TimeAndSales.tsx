import { View } from "nsh";
import { TimeAndSales } from "ely/ui";
import { sample } from "../samples/finance";

/** 0367 TimeAndSales: prints as they cross, newest on top, buyer or seller initiated; a chip keeps only block-size prints. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimeAndSales prints={sample.prints} block={1000} />
      <TimeAndSales prints={sample.prints} block={1000} variant="ledger" size="small" />
    </View>
  );
}
