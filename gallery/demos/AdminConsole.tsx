import { View } from "nsh";
import { AdminConsole } from "ely/saas";
import { sample } from "../samples/saas";

/** 1156 AdminConsole: the staff's view of any customer: an account found by name, its owner and plan on a card with figures, a menu of support actions, and the log of what staff did. */
export function Demo() {
  return (
    <View class="gap-6">
      <AdminConsole accounts={sample.accounts} owners={sample.account_owners} plans={sample.account_plans} seats={sample.account_seats} lines={sample.admin_log} />
      <AdminConsole accounts={sample.accounts} owners={sample.account_owners} plans={sample.account_plans} seats={sample.account_seats} lines={sample.admin_log} variant="bare" />
    </View>
  );
}
