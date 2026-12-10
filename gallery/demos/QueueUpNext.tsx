import { View } from "nsh";
import { QueueUpNext } from "ely/media";
import { sample } from "../samples/media";

/** 2011 QueueUpNext: the listening queue: each episode with keys to move it up or take it out, and a key to clear the queue. */
export function Demo() {
  return (
    <View class="gap-6">
      <QueueUpNext titles={sample.episode_titles} shows={sample.shows} />
      <QueueUpNext titles={sample.episode_titles} shows={sample.shows} variant="card" />
    </View>
  );
}
