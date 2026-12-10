import { View } from "nsh";
import { SocialScheduler } from "ely/media";
import { sample } from "../samples/media";

/** 2061 SocialScheduler: posts queued for the social accounts: a calendar of the month, the posts on the chosen day with their network and time, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <SocialScheduler day="2026-12-09" posts={sample.social_posts} networks={sample.networks} times={["08:00", "12:30", "18:15"]} />
      <SocialScheduler day="2026-12-10" posts={[]} networks={[]} times={[]} variant="plain" />
    </View>
  );
}
