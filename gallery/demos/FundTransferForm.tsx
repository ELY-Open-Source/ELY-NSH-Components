import { View } from "nsh";
import { FundTransferForm } from "ely/finance";
import { sample } from "../samples/finance";

/** 0457 FundTransferForm: moving money in or out: direction, bank account and amount, when it lands and what it costs listed before it is sent. */
export function Demo() {
  return (
    <View class="gap-6">
      <FundTransferForm banks={sample.banks} available={10570.5} />
      <FundTransferForm banks={sample.banks} available={10570.5} variant="bare" size="small" />
    </View>
  );
}
