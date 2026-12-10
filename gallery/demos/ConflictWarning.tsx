import { View } from "nsh";
import { ConflictWarning } from "ely/home";
import { sample } from "../samples/home";

/** 1593 ConflictWarning: two automations fight over one device: a note on the clash, the two automations, and keys to keep one or edit. */
export function Demo() {
  return (
    <View class="gap-6">
      <ConflictWarning device="Hall light" names={sample.conflict_names} actions={sample.conflict_actions} />
      <ConflictWarning device="Thermostat" names={sample.conflict_names} actions={sample.conflict_actions} variant="warning" />
    </View>
  );
}
