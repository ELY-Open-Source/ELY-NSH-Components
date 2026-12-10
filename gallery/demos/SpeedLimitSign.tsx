import { View } from "nsh";
import { SpeedLimitSign } from "ely/car";

/** 1640 SpeedLimitSign: the speed limit sign for the road, and a lamp that lights while the car is over it. */
export function Demo() {
  return (
    <View class="gap-6">
      <SpeedLimitSign limit={50} speed={56} />
      <SpeedLimitSign limit={110} speed={98} variant="ruler" />
    </View>
  );
}
