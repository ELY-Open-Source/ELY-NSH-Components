import { View } from "nsh";
import { KycStatusCard } from "ely/finance";

/** 0444 KycStatusCard: identity verification as numbered stops, the state on a badge and the next step one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <KycStatusCard value={1} state={0} />
      <KycStatusCard value={3} state={3} variant="rail" />
    </View>
  );
}
