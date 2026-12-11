import { View } from "nsh";
import { OdorantLevel } from "ely/energy";

/** 2408 OdorantLevel: the odorant tank: its level on a ring of lamps, a lamp once it runs low, and the injection rate to set. */
export function Demo() {
  return (
    <View class="gap-6">
      <OdorantLevel level={0.64} rate={16} />
      <OdorantLevel level={0.12} rate={18.5} variant="ink" />
    </View>
  );
}
