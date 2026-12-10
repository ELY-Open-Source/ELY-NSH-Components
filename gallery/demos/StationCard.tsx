import { View } from "nsh";
import { StationCard } from "ely/industry";

/** 2197 StationCard: one work station: its name and operator, whether it runs, parts made on a counter, and the current cycle as a bar. */
export function Demo() {
  return (
    <View class="gap-6">
      <StationCard name="Weld 2" operator="R. Ortiz" parts={214} cycle={62} running />
      <StationCard name="Inspect 1" operator="M. Chen" parts={198} cycle={0} variant="rail" />
    </View>
  );
}
