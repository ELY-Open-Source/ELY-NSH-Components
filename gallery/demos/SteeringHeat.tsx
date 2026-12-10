import { View } from "nsh";
import { SteeringHeat } from "ely/car";

/** 1675 SteeringHeat: the heated wheel: a rocker to switch it, the level, and lamps that show the warmth. */
export function Demo() {
  return (
    <View class="gap-6">
      <SteeringHeat checked level={1} />
      <SteeringHeat level={0} variant="ink" />
    </View>
  );
}
