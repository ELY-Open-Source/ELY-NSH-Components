import { View } from "nsh";
import { CounterpartyList } from "ely/energy";
import { sample } from "../samples/energy";

/** 2371 CounterpartyList: trading counterparties: a field to find one, and each with its rating, credit limit and exposure, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <CounterpartyList names={sample.counterparties} details={sample.counterparty_details} />
      <CounterpartyList names={sample.counterparties} details={sample.counterparty_details} variant="quiet" />
    </View>
  );
}
