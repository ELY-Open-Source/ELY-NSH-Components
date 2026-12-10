import { View } from "nsh";
import { AddOnsList } from "ely/saas";
import { sample } from "../samples/saas";

/** 1119 AddOnsList: extras that can be added to a plan: cards with what each does and its monthly price, ticked when on, the monthly total of the ticked ones, and a key to apply. */
export function Demo() {
  return (
    <View class="gap-6">
      <AddOnsList names={sample.addons} hints={sample.addon_hints} prices={sample.addon_prices} active={[0]} currency="USD" />
      <AddOnsList names={sample.addons} hints={sample.addon_hints} prices={sample.addon_prices} active={[1, 2]} currency="USD" variant="list" />
    </View>
  );
}
