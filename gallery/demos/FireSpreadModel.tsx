import { View } from "nsh";
import { FireSpreadModel } from "ely/gov";
import { sample } from "../samples/gov";

/** 2460 FireSpreadModel: a wildfire spread forecast: the weather driving it, the chance of fire reaching each sector by hour in a grid, and the burned area over the hours. */
export function Demo() {
  return (
    <View class="gap-6">
      <FireSpreadModel conditions={sample.fire_conditions} sectors={sample.fire_sectors} hours={sample.forecast_hours} chance={sample.fire_chance} burned={[40, 95, 160, 240, 310, 380]} />
      <FireSpreadModel conditions={sample.fire_conditions} sectors={sample.fire_sectors} hours={sample.forecast_hours} chance={sample.fire_chance} burned={[40, 95, 160, 240, 310, 380]} variant="dots" />
    </View>
  );
}
