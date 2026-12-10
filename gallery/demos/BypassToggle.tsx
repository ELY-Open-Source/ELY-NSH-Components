import { View } from "nsh";
import { BypassToggle } from "ely/audio";

/** 1366 BypassToggle: turning an effect off without removing it: a rocker with the effect's name, and a lamp lit while the effect is in. */
export function Demo() {
  return (
    <View class="gap-6">
      <BypassToggle name="Reverb" checked />
      <BypassToggle name="Delay" variant="ink" />
    </View>
  );
}
