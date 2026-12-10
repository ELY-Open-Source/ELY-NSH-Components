import { View } from "nsh";
import { AutomationLog } from "ely/home";
import { sample } from "../samples/home";

/** 1588 AutomationLog: what the automations did, line by line, filtered by level, following the newest. */
export function Demo() {
  return (
    <View class="gap-6">
      <AutomationLog lines={sample.log_lines} />
      <AutomationLog lines={sample.log_lines} variant="bare" />
    </View>
  );
}
