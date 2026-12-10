import { View } from "nsh";
import { StatusSetter } from "ely/social";
import { sample } from "../samples/social";

/** 1892 StatusSetter: where a status is set: an emoji key, the status line, when it clears, your presence, and set and clear keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <StatusSetter status={sample.status_line} presence={0} />
      <StatusSetter status="" presence={2} variant="card" />
    </View>
  );
}
