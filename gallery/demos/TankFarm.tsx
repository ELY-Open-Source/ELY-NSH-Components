import { View } from "nsh";
import { TankFarm } from "ely/energy";
import { sample } from "../samples/energy";

/** 2405 TankFarm: the tank farm: each tank's fill in a ring with its product beneath. */
export function Demo() {
  return (
    <View class="gap-6">
      <TankFarm tanks={sample.tanks} products={sample.tank_products} fill={[72, 41, 88, 15, 63, 97]} />
      <TankFarm tanks={sample.tanks} products={sample.tank_products} fill={[72, 41, 88, 15, 63, 97]} variant="segments" />
    </View>
  );
}
