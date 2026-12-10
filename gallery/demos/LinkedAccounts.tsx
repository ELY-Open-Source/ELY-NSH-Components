import { View } from "nsh";
import { LinkedAccounts } from "ely/social";
import { sample } from "../samples/social";

/** 1950 LinkedAccounts: other accounts tied to this one: each service with the account linked or a connect key, and a disconnect key that asks first. */
export function Demo() {
  return (
    <View class="gap-6">
      <LinkedAccounts services={sample.services} handles={sample.service_handles} />
      <LinkedAccounts services={sample.services} handles={["", "", ""]} variant="ink" />
    </View>
  );
}
