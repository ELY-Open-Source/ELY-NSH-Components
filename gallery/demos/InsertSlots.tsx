import { View } from "nsh";
import { InsertSlots } from "ely/audio";
import { sample } from "../samples/audio";

/** 1296 InsertSlots: the effects inserted on a channel, in order: per slot a bypass key, the effect name or an empty slot to fill, and a key to remove it. */
export function Demo() {
  return (
    <View class="gap-6">
      <InsertSlots slots={sample.insert_names} bypassed={[1]} />
      <InsertSlots slots={sample.insert_names} variant="quiet" />
    </View>
  );
}
