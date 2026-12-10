import { View } from "nsh";
import { AccountCardStack } from "ely/banking";
import { sample } from "../samples/banking";

/** 0476 AccountCardStack: the accounts as a deck of cards, the chosen one inked on top; the others open with their key or by the dots. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountCardStack names={sample.account_names} numbers={sample.account_numbers} balances={sample.account_balances} />
      <AccountCardStack names={sample.account_names} numbers={sample.account_numbers} balances={sample.account_balances} variant="strip" />
    </View>
  );
}
