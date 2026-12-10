import { View } from "nsh";
import { EnableToggleList } from "ely/home";
import { sample } from "../samples/home";

/** 1594 EnableToggleList: every automation with its own switch, to turn many on or off at once. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnableToggleList names={sample.automations} on={sample.automations_on} />
      <EnableToggleList names={sample.automations} on={sample.automations_on} variant="dot" />
    </View>
  );
}
