import { View } from "nsh";
import { SeatHeatVent } from "ely/car";

/** 1673 SeatHeatVent: seat heating and cooling for the front seats, a lever each that clicks through off and three levels. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatHeatVent values={[2, 0, 0, 1]} />
      <SeatHeatVent values={[0, 3, 1, 0]} variant="rocker" />
    </View>
  );
}
