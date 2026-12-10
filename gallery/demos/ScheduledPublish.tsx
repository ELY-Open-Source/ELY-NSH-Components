import { View } from "nsh";
import { ScheduledPublish } from "ely/media";

/** 2018 ScheduledPublish: setting when a video goes live: the date and time, the time zone in use, the count to that moment, and a schedule key. */
export function Demo() {
  return (
    <View class="gap-6">
      <ScheduledPublish when="2026-12-18T09:00" zone="CET" target={1797580800000} />
      <ScheduledPublish when="2026-12-24T18:30" zone="UTC" target={1798137000000} variant="inline" />
    </View>
  );
}
