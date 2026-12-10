import { View } from "nsh";
import { EtaPanel } from "ely/car";

/** 1642 EtaPanel: the arrival: the clock time, the minutes left, and a ring of the trip done. */
export function Demo() {
  return (
    <View class="gap-6">
      <EtaPanel arrival="14:32" minutes={18} done={60} />
      <EtaPanel arrival="09:05" minutes={4} done={92} variant="segments" />
    </View>
  );
}
