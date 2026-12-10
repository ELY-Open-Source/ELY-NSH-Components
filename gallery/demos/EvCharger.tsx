import { View } from "nsh";
import { EvCharger } from "ely/home";

/** 1563 EvCharger: the car charger: a lamp while the car is plugged in, the car's charge, the rate now, the current limit, and a key to start or stop. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvCharger connected running charge={64} kw={7.2} amps={32} />
      <EvCharger charge={18} kw={0} amps={16} variant="cells" />
    </View>
  );
}
