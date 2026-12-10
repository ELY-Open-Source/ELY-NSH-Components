import { View } from "nsh";
import { ParkingAssist } from "ely/car";

/** 1690 ParkingAssist: parking sensors: lamps that fill as the front and rear close in, the nearest gap in centimetres, and what to do. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParkingAssist front={0.2} rear={0.9} nearest={25} />
      <ParkingAssist front={0.5} rear={0} nearest={80} variant="dot" />
    </View>
  );
}
