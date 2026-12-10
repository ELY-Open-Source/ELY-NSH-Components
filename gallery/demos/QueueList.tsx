import { View } from "nsh";
import { QueueList } from "ely/audio";
import { sample } from "../samples/audio";

/** 1371 QueueList: what plays next: the queue with each track's length, the track playing marked, how many are left, and a key to clear the queue. */
export function Demo() {
  return (
    <View class="gap-6">
      <QueueList tracks={sample.queue_tracks} durations={sample.queue_times} current={1} playing />
      <QueueList tracks={sample.queue_tracks} durations={sample.queue_times} variant="blocks" />
    </View>
  );
}
