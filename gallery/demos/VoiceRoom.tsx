import { View } from "nsh";
import { VoiceRoom } from "ely/social";
import { sample } from "../samples/social";

/** 1932 VoiceRoom: a live audio room: its topic, the speakers on stage with their status, the listeners counted, and raise-hand and leave keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoiceRoom topic={sample.room_topic} speakers={sample.people} statuses={[0, 2, 1, 0]} listeners={318} />
      <VoiceRoom topic={sample.room_topic} speakers={sample.people} statuses={[2, 0, 0, 3]} listeners={12} variant="stack" />
    </View>
  );
}
