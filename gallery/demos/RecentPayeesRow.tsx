import { View } from "nsh";
import { RecentPayeesRow } from "ely/banking";
import { sample } from "../samples/banking";

/** 0490 RecentPayeesRow: the people paid lately as overlapping avatars over a row of keys by name; a new payee one key further. */
export function Demo() {
  return (
    <View class="gap-6">
      <RecentPayeesRow names={sample.payees} />
      <RecentPayeesRow names={sample.payees} variant="primary" size="small" />
    </View>
  );
}
