import { View } from "nsh";
import { ChargePortControl } from "ely/car";

/** 1697 ChargePortControl: the charge port door: a rocker to open or close it, the port light, and what the port is doing. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChargePortControl checked lit />
      <ChargePortControl variant="ink" />
    </View>
  );
}
