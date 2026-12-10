import { View } from "nsh";
import { LiveAudioRoom } from "ely/media";
import { sample } from "../samples/media";

/** 2008 LiveAudioRoom: a live talk room: its topic with a live badge, the speakers with their status, the listeners stacked with a count, a raise-hand key and a leave key. */
export function Demo() {
  return (
    <View class="gap-6">
      <LiveAudioRoom topic={sample.room_topic} speakers={sample.hosts} statuses={[0, 2, 1]} listeners={sample.listeners} />
      <LiveAudioRoom topic={sample.room_topic} speakers={sample.hosts} statuses={[2, 0, 0]} listeners={sample.listeners} variant="stack" />
    </View>
  );
}
