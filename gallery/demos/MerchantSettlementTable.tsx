import { View } from "nsh";
import { MerchantSettlementTable } from "ely/banking";
import { sample } from "../samples/banking";

/** 0539 MerchantSettlementTable: a merchant's settlements: gross, fees and net in a strip, rows filtered by status, paged. */
export function Demo() {
  return (
    <View class="gap-6">
      <MerchantSettlementTable figures={sample.settlement_figures} rows={sample.settlements} pages={4} />
      <MerchantSettlementTable figures={sample.settlement_figures} rows={sample.settlements} pages={4} variant="striped" />
    </View>
  );
}
