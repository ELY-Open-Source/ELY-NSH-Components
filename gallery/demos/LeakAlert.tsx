import { View } from "nsh";
import { LeakAlert } from "ely/home";

/** 1550 LeakAlert: water found: a warning with where, a key to shut the main valve, and the valve's state. */
export function Demo() {
  return (
    <View class="gap-6">
      <LeakAlert room="Laundry" checked />
      <LeakAlert room="Basement" variant="info" />
    </View>
  );
}
