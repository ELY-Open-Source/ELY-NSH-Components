import { View } from "nsh";
import { SaveSlots } from "ely/game";
import { sample } from "../samples/game";

/** 2093 SaveSlots: the save slots: each with its shot, the place, time played and when it was saved, a load key and a delete that asks first; empty slots offer a new game. */
export function Demo() {
  return (
    <View class="gap-6">
      <SaveSlots shots={[sample.shots[0], sample.shots[1], ""]} places={sample.places} played={sample.play_times} saved={sample.save_times} />
      <SaveSlots shots={[sample.shots[2], ""]} places={sample.places} played={sample.play_times} saved={sample.save_times} variant="film" />
    </View>
  );
}
