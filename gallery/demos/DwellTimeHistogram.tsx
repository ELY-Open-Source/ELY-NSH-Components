import { View } from "nsh";
import { DwellTimeHistogram } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0815 DwellTimeHistogram: how long trailers sit in the yard, as a histogram of dwell hours, with the median and the share over the target as readings. */
export function Demo() {
  return (
    <View class="gap-6">
      <DwellTimeHistogram buckets={sample.dwell_buckets} counts={[14, 31, 22, 12, 6, 3]} values={sample.dwell_values} />
      <DwellTimeHistogram buckets={sample.dwell_buckets} counts={[14, 31, 22, 12, 6, 3]} values={sample.dwell_values} variant="grouped" />
    </View>
  );
}
