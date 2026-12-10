import { View } from "nsh";
import { WithdrawalStatus } from "ely/finance";
import { sample } from "../samples/finance";

/** 0459 WithdrawalStatus: a withdrawal along its stops from requested to arrived, its terms listed; it can be cancelled until approved. */
export function Demo() {
  return (
    <View class="gap-6">
      <WithdrawalStatus value={1} terms={sample.withdrawal_terms} />
      <WithdrawalStatus value={3} terms={sample.withdrawal_terms} variant="numbered" />
    </View>
  );
}
