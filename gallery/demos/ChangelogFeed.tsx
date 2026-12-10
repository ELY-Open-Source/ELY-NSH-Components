import { View } from "nsh";
import { ChangelogFeed } from "ely/saas";
import { sample } from "../samples/saas";

/** 1141 ChangelogFeed: what changed in the product, newest first: posts filtered by kind, each tagged new, improved or fixed with its date, a key for older ones and a key to subscribe. */
export function Demo() {
  return (
    <View class="gap-6">
      <ChangelogFeed titles={sample.changes} dates={sample.change_dates} kinds={sample.change_kinds} />
      <ChangelogFeed titles={sample.changes} dates={sample.change_dates} kinds={sample.change_kinds} variant="cards" />
    </View>
  );
}
