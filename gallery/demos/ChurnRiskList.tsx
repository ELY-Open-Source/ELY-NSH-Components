import { View } from "nsh";
import { ChurnRiskList } from "ely/saas";
import { sample } from "../samples/saas";

/** 1155 ChurnRiskList: accounts likely to leave: a risk floor dragged on a slider, the revenue at risk above it, and the accounts ranked by risk with revenue and last seen. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChurnRiskList accounts={sample.accounts} revenue={sample.account_revenue} risk={sample.account_risk} seen={sample.account_seen} currency="USD" />
      <ChurnRiskList accounts={sample.accounts} revenue={sample.account_revenue} risk={sample.account_risk} seen={sample.account_seen} currency="USD" variant="ledger" />
    </View>
  );
}
