import { View } from "nsh";
import { LiveBlog } from "ely/media";
import { sample } from "../samples/media";

/** 1966 LiveBlog: a story told as it happens: a live badge and update count, the updates on a rail newest first with the latest pulsing, and a key for new ones waiting. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveBlog updates={sample.updates} times={sample.update_times} details={sample.update_details} waiting={2} />
      <LiveBlog updates={sample.updates} times={sample.update_times} details={sample.update_details} variant="ledger" />
    </View>
  );
}
