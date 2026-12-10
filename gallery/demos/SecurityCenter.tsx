import { View } from "nsh";
import { SecurityCenter } from "ely/banking";

/** 0579 SecurityCenter: an account's security at a glance: a score ring, then each check with its lamp and a key to fix what is off. */
export function Demo() {
  return (
    <View class="gap-6">
      <SecurityCenter passed={[0, 2, 3]} />
      <SecurityCenter passed={[0, 1, 2, 3]} variant="inset" />
    </View>
  );
}
