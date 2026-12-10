import { View } from "nsh";
import { SeatPosition } from "ely/car";

/** 1674 SeatPosition: the driver's seat: a pad for forward and back, up and down, the backrest angle, and memory keys. */
export function Demo() {
  return (
    <View class="gap-6">
      <SeatPosition position={[0.5, 0.4]} recline={105} />
      <SeatPosition position={[0.3, 0.7]} recline={112} variant="scope" />
    </View>
  );
}
