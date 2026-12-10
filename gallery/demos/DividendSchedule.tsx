import { View } from "nsh";
import { DividendSchedule } from "ely/finance";
import { sample } from "../samples/finance";

/** 0406 DividendSchedule: upcoming dividends on a timeline by pay date, the next one counted down and the year's income totalled. */
export function Demo() {
  return (
    <View class="gap-6">
      <DividendSchedule events={sample.dividends} dates={sample.dividend_dates} details={sample.dividend_details} next={Date.now() + 6 * 86400e3} total={sample.dividend_total} />
      <DividendSchedule events={sample.dividends} dates={sample.dividend_dates} details={sample.dividend_details} total={sample.dividend_total} variant="ledger" />
    </View>
  );
}
