import { View } from "nsh";
import { StatAllocation } from "ely/game";

/** 2118 StatAllocation: spending points on attributes: the points left, each attribute with keys to add or take back a point, and keys to confirm or start over. */
export function Demo() {
  return (
    <View class="gap-6">
      <StatAllocation base={[10, 8, 12, 9, 11, 7]} points={5} />
      <StatAllocation base={[4, 6, 5, 7, 3, 5]} points={2} variant="ink" />
    </View>
  );
}
