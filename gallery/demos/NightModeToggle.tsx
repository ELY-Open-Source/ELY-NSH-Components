import { View } from "nsh";
import { NightModeToggle } from "ely/home";

/** 1531 NightModeToggle: night mode: a rocker, and the hours it runs from and to. */
export function Demo() {
  return (
    <View class="gap-6">
      <NightModeToggle checked from="22:30" to="06:30" />
      <NightModeToggle from="23:00" to="07:00" variant="ink" />
    </View>
  );
}
