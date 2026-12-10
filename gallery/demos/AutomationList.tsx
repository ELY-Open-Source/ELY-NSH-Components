import { View } from "nsh";
import { AutomationList } from "ely/home";
import { sample } from "../samples/home";

/** 1577 AutomationList: the home's automations, each with what starts it; swipe a row to pin, share or delete it. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutomationList names={sample.automations} triggers={sample.automation_triggers} />
      <AutomationList names={sample.automations} triggers={sample.automation_triggers} variant="plates" />
    </View>
  );
}
