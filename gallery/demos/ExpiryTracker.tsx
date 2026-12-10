import { View } from "nsh";
import { ExpiryTracker } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0745 ExpiryTracker: stock nearing its expiry: units expiring per week as bars over a window picked on a segment, and the lots inside the window listed with their dates. */
export function Demo() {
  return (
    <View class="gap-6">
      <ExpiryTracker weeks={sample.weeks} units={sample.expiring_units} lots={sample.expiry_lots} dates={sample.expiry_dates} within={[0, 1, 3, 6, 9, 11]} />
      <ExpiryTracker weeks={sample.weeks} units={sample.expiring_units} lots={sample.expiry_lots} dates={sample.expiry_dates} within={[0, 1, 3, 6, 9, 11]} variant="histogram" />
    </View>
  );
}
