import { View } from "nsh";
import { KillSwitchPanel } from "ely/finance";

/** 0455 KillSwitchPanel: the emergency stop: held through to halt all trading and pull working orders, the halted state lit until trading resumes. */
export function Demo() {
  return (
    <View class="gap-6">
      <KillSwitchPanel working={12} />
      <KillSwitchPanel halted working={0} size="large" />
    </View>
  );
}
