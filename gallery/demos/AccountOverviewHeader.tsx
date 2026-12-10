import { View } from "nsh";
import { AccountOverviewHeader } from "ely/finance";
import { sample } from "../samples/finance";

/** 0456 AccountOverviewHeader: the account holder with tier and account number, equity, cash, buying power and the day's P&L in a strip, settings one press away. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountOverviewHeader holder={sample.holder} account={sample.account_number} tier={sample.tier} figures={sample.account_figures} />
      <AccountOverviewHeader holder={sample.holder} account={sample.account_number} tier={sample.tier} figures={sample.account_figures} variant="ink" />
    </View>
  );
}
