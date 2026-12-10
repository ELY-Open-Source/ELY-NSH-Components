import { View } from "nsh";
import { DateRangeBar } from "ely/saas";

/** 1065 DateRangeBar: the period a dashboard covers: preset ranges in a segmented strip, a custom range on a calendar, and a switch to compare with the period before. */
export function Demo() {
  return (
    <View class="gap-6">
      <DateRangeBar value="2026-12-01/2026-12-07" />
      <DateRangeBar value="2026-11-01/2026-11-30" variant="solid" size="large" />
    </View>
  );
}
