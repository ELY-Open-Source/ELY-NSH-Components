import { View } from "nsh";
import { GarageDoor } from "ely/home";

/** 1511 GarageDoor: the garage door: how far it is up as a row of lamps, a lamp while it stands open, and a key held down to move it. */
export function Demo() {
  return (
    <View class="gap-6">
      <GarageDoor open height={1} />
      <GarageDoor height={0} variant="dot" />
    </View>
  );
}
