import { View } from "nsh";
import { ContentCalendar } from "ely/media";
import { sample } from "../samples/media";

/** 2021 ContentCalendar: what goes out when: a week of posts as blocks on the hour grid, or the same posts day by day, with a switch between the two. */
export function Demo() {
  return (
    <View class="gap-6">
      <ContentCalendar start="2026-12-07" posts={sample.posts} />
      <ContentCalendar start="2026-12-07" posts={sample.posts} variant="day" />
    </View>
  );
}
