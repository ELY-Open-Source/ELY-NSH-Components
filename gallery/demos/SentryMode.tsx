import { View } from "nsh";
import { SentryMode } from "ely/car";
import { sample } from "../samples/car";

/** 1688 SentryMode: sentry mode: a power key, a lamp while it records, and the events it caught on a rail. */
export function Demo() {
  return (
    <View class="gap-6">
      <SentryMode checked events={sample.sentry_events} times={sample.sentry_times} />
      <SentryMode events={[]} times={[]} variant="ledger" />
    </View>
  );
}
