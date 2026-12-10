import { View } from "nsh";
import { SirenButton } from "ely/home";

/** 1555 SirenButton: the siren: a lamp while it sounds, a key held to sound or stop it, and a line on what it does. */
export function Demo() {
  return (
    <View class="gap-6">
      <SirenButton />
      <SirenButton running variant="accent" />
    </View>
  );
}
