import { View } from "nsh";
import { HealthBar } from "ely/game";

/** 2071 HealthBar: a vital bar: what it measures with the amount left out of the most, the bar filling to it, and a warning once it runs low. */
export function Demo() {
  return (
    <View class="gap-6">
      <HealthBar value={84} max={120} />
      <HealthBar value={40} max={90} variant="mana" />
      <HealthBar value={18} max={100} variant="stamina" size="large" />
    </View>
  );
}
