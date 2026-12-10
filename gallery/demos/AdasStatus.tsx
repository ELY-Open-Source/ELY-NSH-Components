import { View } from "nsh";
import { AdasStatus } from "ely/car";

/** 1622 AdasStatus: each driver assist with a lamp for off, standby or active, and its name. */
export function Demo() {
  return (
    <View class="gap-6">
      <AdasStatus states={[2, 2, 1, 0]} />
      <AdasStatus states={[0, 1, 0, 0]} variant="inset" />
    </View>
  );
}
