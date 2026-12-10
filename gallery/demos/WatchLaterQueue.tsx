import { View } from "nsh";
import { WatchLaterQueue } from "ely/media";
import { sample } from "../samples/media";

/** 1988 WatchLaterQueue: videos saved for later: the count and a play-all key, then rows that slide aside to pin, share or remove, with an undo. */
export function Demo() {
  return (
    <View class="gap-6">
      <WatchLaterQueue titles={sample.video_titles} details={sample.video_details} />
      <WatchLaterQueue titles={sample.video_titles} details={sample.video_details} variant="plates" />
    </View>
  );
}
