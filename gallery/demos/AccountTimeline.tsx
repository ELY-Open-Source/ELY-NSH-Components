import { View } from "nsh";
import { AccountTimeline } from "ely/saas";
import { sample } from "../samples/saas";

/** 1154 AccountTimeline: everything that happened to one customer account, in order: the kinds of event to show picked as chips, the events on a rail with their details, and a count by kind. */
export function Demo() {
  return (
    <View class="gap-6">
      <AccountTimeline kinds={sample.event_kinds} events={sample.account_events} times={sample.account_times} details={sample.account_details} members={sample.account_members} />
      <AccountTimeline kinds={sample.event_kinds} events={sample.account_events} times={sample.account_times} details={sample.account_details} members={sample.account_members} variant="ledger" />
    </View>
  );
}
