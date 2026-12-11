import { View } from "nsh";
import { GridAlarmPanel } from "ely/energy";
import { sample } from "../samples/energy";

/** 2317 GridAlarmPanel: the grid annunciator: a lamp for each alarm, lit while it is active, and keys to acknowledge and silence. */
export function Demo() {
  return (
    <View class="gap-6">
      <GridAlarmPanel alarms={sample.grid_alarms} active={[0, 3, 5]} />
      <GridAlarmPanel alarms={sample.grid_alarms} active={[2]} variant="signal" />
    </View>
  );
}
