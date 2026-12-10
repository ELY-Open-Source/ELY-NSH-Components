import { View } from "nsh";
import { RemainingUsefulLife } from "ely/industry";

/** 2213 RemainingUsefulLife: how long a part has left: the life used on a ring, the days left on a readout, the health trend, and how sure the forecast is. */
export function Demo() {
  return (
    <View class="gap-6">
      <RemainingUsefulLife name="Bearing 6205 DE" used={72} days={41} history={[0.98, 0.95, 0.93, 0.9, 0.86, 0.81, 0.74]} confidence={82} />
      <RemainingUsefulLife name="Gearbox oil" used={35} days={160} history={[0.99, 0.98, 0.97, 0.97, 0.95]} confidence={64} variant="segments" />
    </View>
  );
}
