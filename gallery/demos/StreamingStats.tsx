import { View } from "nsh";
import { StreamingStats } from "ely/audio";
import { sample } from "../samples/audio";

/** 1386 StreamingStats: how a release streams: the total with its change and trend, streams per day as a line, and the top countries as a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <StreamingStats total="184K" delta="+12%" trend={sample.weekly_streams} days={sample.week_days} daily={sample.daily_streams} countries={sample.top_countries} />
      <StreamingStats total="2.1M" delta="-3%" trend={sample.weekly_streams} days={sample.week_days} daily={sample.daily_streams} countries={sample.top_countries} variant="ink" />
    </View>
  );
}
